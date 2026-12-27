use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::Argon2;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rand::RngCore;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;
use zeroize::Zeroize;

const SERVICE_NAME: &str = "com.local.ai-quota-router";

#[derive(Debug, Error)]
pub enum SecretError {
    #[error("OS Keychain error: {0}")]
    Keyring(String),
    #[error("Encrypted vault error: {0}")]
    Vault(String),
    #[error("Secret not found for ref: {0}")]
    NotFound(String),
}

pub struct SecretStore {
    fallback_vault_path: PathBuf,
    fallback_passphrase: Option<String>,
}

impl SecretStore {
    pub fn new(app_data_dir: PathBuf, fallback_passphrase: Option<String>) -> Self {
        Self {
            fallback_vault_path: app_data_dir.join("secrets.vault.enc"),
            fallback_passphrase,
        }
    }

    pub fn set_secret(&self, key_ref: &str, secret_value: &str) -> Result<(), SecretError> {
        if let Ok(entry) = keyring::Entry::new(SERVICE_NAME, key_ref) {
            if entry.set_password(secret_value).is_ok() {
                return Ok(());
            }
        }
        self.set_in_encrypted_vault(key_ref, secret_value)
    }

    pub fn get_secret(&self, key_ref: &str) -> Result<String, SecretError> {
        if let Ok(entry) = keyring::Entry::new(SERVICE_NAME, key_ref) {
            if let Ok(val) = entry.get_password() {
                return Ok(val);
            }
        }
        self.get_from_encrypted_vault(key_ref)
    }

    pub fn delete_secret(&self, key_ref: &str) -> Result<(), SecretError> {
        if let Ok(entry) = keyring::Entry::new(SERVICE_NAME, key_ref) {
            let _ = entry.delete_credential();
        }
        let _ = self.delete_from_encrypted_vault(key_ref);
        Ok(())
    }

    fn resolve_or_create_machine_passphrase(&self) -> Result<String, SecretError> {
        if let Some(ref p) = self.fallback_passphrase {
            return Ok(p.clone());
        }
        let key_file = self
            .fallback_vault_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join(".vault.key");
        if key_file.exists() {
            if let Ok(existing) = fs::read_to_string(&key_file) {
                let trimmed = existing.trim();
                if !trimmed.is_empty() {
                    return Ok(trimmed.to_string());
                }
            }
        }
        if let Some(parent) = key_file.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut raw = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut raw);
        let generated = B64.encode(raw);
        fs::write(&key_file, &generated).map_err(|e| SecretError::Vault(e.to_string()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&key_file, fs::Permissions::from_mode(0o600));
        }
        #[cfg(windows)]
        {
            // Harden the vault passphrase file: strip inherited ACEs and grant access
            // only to the current user (best-effort; OS keyring remains the primary store).
            if let Ok(user) = std::env::var("USERNAME") {
                if !user.is_empty() {
                    let granted = std::process::Command::new("icacls")
                        .arg(&key_file)
                        .arg("/grant:r")
                        .arg(format!("{user}:F"))
                        .output()
                        .map(|o| o.status.success())
                        .unwrap_or(false);
                    if granted {
                        let _ = std::process::Command::new("icacls")
                            .arg(&key_file)
                            .arg("/inheritance:r")
                            .output();
                    }
                }
            }
        }
        Ok(generated)
    }

    fn derive_key(&self, salt: &[u8]) -> Result<[u8; 32], SecretError> {
        let pass = self.resolve_or_create_machine_passphrase()?;
        let mut key = [0u8; 32];
        Argon2::default()
            .hash_password_into(pass.as_bytes(), salt, &mut key)
            .map_err(|e| SecretError::Vault(e.to_string()))?;
        Ok(key)
    }

    fn load_vault_map(&self) -> Result<HashMap<String, String>, SecretError> {
        if !self.fallback_vault_path.exists() {
            return Ok(HashMap::new());
        }
        let encoded = fs::read_to_string(&self.fallback_vault_path)
            .map_err(|e| SecretError::Vault(e.to_string()))?;
        let raw = B64
            .decode(encoded.trim())
            .map_err(|e| SecretError::Vault(e.to_string()))?;
        if raw.len() < 28 {
            return Err(SecretError::Vault("Corrupted vault file".into()));
        }
        let (salt, rest) = raw.split_at(16);
        let (nonce_bytes, ciphertext) = rest.split_at(12);
        let mut key = self.derive_key(salt)?;
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| SecretError::Vault(e.to_string()))?;
        let plaintext = cipher
            .decrypt(Nonce::from_slice(nonce_bytes), ciphertext)
            .map_err(|_| SecretError::Vault("Failed to decrypt vault".into()))?;
        key.zeroize();
        serde_json::from_slice(&plaintext).map_err(|e| SecretError::Vault(e.to_string()))
    }

    fn save_vault_map(&self, map: &HashMap<String, String>) -> Result<(), SecretError> {
        if let Some(parent) = self.fallback_vault_path.parent() {
            fs::create_dir_all(parent).map_err(|e| SecretError::Vault(e.to_string()))?;
        }
        let mut salt = [0u8; 16];
        let mut nonce_bytes = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut salt);
        rand::thread_rng().fill_bytes(&mut nonce_bytes);

        let mut key = self.derive_key(&salt)?;
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| SecretError::Vault(e.to_string()))?;
        let plaintext = serde_json::to_vec(map).map_err(|e| SecretError::Vault(e.to_string()))?;
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce_bytes), plaintext.as_ref())
            .map_err(|e| SecretError::Vault(e.to_string()))?;
        key.zeroize();

        let mut out = Vec::with_capacity(28 + ciphertext.len());
        out.extend_from_slice(&salt);
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ciphertext);
        fs::write(&self.fallback_vault_path, B64.encode(out))
            .map_err(|e| SecretError::Vault(e.to_string()))
    }

    fn set_in_encrypted_vault(&self, key_ref: &str, value: &str) -> Result<(), SecretError> {
        let mut map = self.load_vault_map()?;
        map.insert(key_ref.to_string(), value.to_string());
        self.save_vault_map(&map)
    }

    fn get_from_encrypted_vault(&self, key_ref: &str) -> Result<String, SecretError> {
        let map = self.load_vault_map()?;
        map.get(key_ref)
            .cloned()
            .ok_or_else(|| SecretError::NotFound(key_ref.to_string()))
    }

    fn delete_from_encrypted_vault(&self, key_ref: &str) -> Result<(), SecretError> {
        let mut map = self.load_vault_map()?;
        map.remove(key_ref);
        self.save_vault_map(&map)
    }
}
