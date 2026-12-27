use crate::db;
use crate::discovery::{verify_key_and_discover_models, KeyVerificationResult};
use crate::keychain::SecretStore;
use crate::models::{ApiKeyConfig, BackupPayloadV3, ProviderDef, RoutingProfile};
use crate::proxy::router::RouterState;
use serde::Serialize;
use sqlx::SqlitePool;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;
use tauri::State;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppRuntimeInfo {
    pub active_port: Arc<AtomicU16>,
    pub local_api_key: String,
    pub db_path_display: String,
    pub http_client: reqwest::Client,
    pub router_state: Arc<RwLock<RouterState>>,
    pub secrets: Arc<SecretStore>,
    pub db_pool: Arc<RwLock<Option<SqlitePool>>>,
}

#[derive(Debug, Serialize)]
pub struct ProxyInfoDto {
    pub port: u16,
    pub base_url: String,
    pub local_api_key: String,
    pub zero_config_ready: bool,
    pub db_location: String,
}

#[derive(Debug, Serialize)]
pub struct AppStateSnapshot {
    pub providers: Vec<ProviderDef>,
    pub keys: Vec<ApiKeyConfig>,
    pub lists: Vec<RoutingProfile>,
    pub aliases: Vec<crate::models::ModelAlias>,
}

#[tauri::command]
pub fn get_proxy_info(info: State<'_, AppRuntimeInfo>) -> ProxyInfoDto {
    let port = info.active_port.load(Ordering::Relaxed);
    ProxyInfoDto {
        port,
        base_url: format!("http://127.0.0.1:{}/v1", port),
        local_api_key: info.local_api_key.clone(),
        zero_config_ready: true,
        db_location: info.db_path_display.clone(),
    }
}

#[tauri::command]
pub async fn verify_and_discover_models(
    info: State<'_, AppRuntimeInfo>,
    base_url: String,
    api_key: String,
) -> Result<KeyVerificationResult, String> {
    Ok(verify_key_and_discover_models(&info.http_client, &base_url, &api_key).await)
}

#[tauri::command]
pub async fn load_app_state(info: State<'_, AppRuntimeInfo>) -> Result<AppStateSnapshot, String> {
    let state = info.router_state.read().await;
    Ok(AppStateSnapshot {
        providers: state.providers.values().cloned().collect(),
        keys: state.api_keys.values().cloned().collect(),
        lists: state.profiles_by_slug.values().cloned().collect(),
        aliases: state
            .model_aliases
            .iter()
            .map(|(a, t)| crate::models::ModelAlias {
                alias: a.clone(),
                target_slug: t.clone(),
            })
            .collect(),
    })
}

#[tauri::command]
pub async fn upsert_model_alias(
    info: State<'_, AppRuntimeInfo>,
    alias: String,
    target_slug: String,
) -> Result<(), String> {
    let alias = alias.trim().to_string();
    if alias.is_empty() {
        return Err("لا يمكن أن يكون الاسم المستعار فارغاً.".into());
    }
    let target_slug = target_slug.trim().to_string();
    {
        let state = info.router_state.read().await;
        if !state.profiles_by_slug.contains_key(&target_slug) {
            return Err(format!("القائمة '{}' غير موجودة.", target_slug));
        }
    }
    let pool_guard = info.db_pool.read().await;
    if let Some(pool) = pool_guard.as_ref() {
        db::upsert_model_alias(pool, &alias, &target_slug)
            .await
            .map_err(|e| format!("تعذر حفظ الاسم المستعار: {}", e))?;
    }
    let mut state = info.router_state.write().await;
    state.model_aliases.insert(alias, target_slug);
    Ok(())
}

#[tauri::command]
pub async fn delete_model_alias(
    info: State<'_, AppRuntimeInfo>,
    alias: String,
) -> Result<(), String> {
    let pool_guard = info.db_pool.read().await;
    if let Some(pool) = pool_guard.as_ref() {
        db::delete_model_alias(pool, &alias)
            .await
            .map_err(|e| format!("تعذر حذف الاسم المستعار: {}", e))?;
    }
    let mut state = info.router_state.write().await;
    state.model_aliases.remove(&alias);
    Ok(())
}

#[tauri::command]
pub async fn upsert_provider(
    info: State<'_, AppRuntimeInfo>,
    provider: ProviderDef,
) -> Result<(), String> {
    if let Some(pool) = info.db_pool.read().await.as_ref() {
        db::upsert_provider(pool, &provider)
            .await
            .map_err(|e| e.to_string())?;
    }
    let mut state = info.router_state.write().await;
    state.providers.insert(provider.id.clone(), provider);
    Ok(())
}

#[tauri::command]
pub async fn delete_provider(
    info: State<'_, AppRuntimeInfo>,
    provider_id: String,
) -> Result<(), String> {
    let orphaned_refs: Vec<String> = {
        let mut state = info.router_state.write().await;
        state.providers.remove(&provider_id);
        let refs: Vec<String> = state
            .api_keys
            .values()
            .filter(|k| k.provider_id == provider_id)
            .map(|k| k.keychain_ref.clone())
            .collect();
        state.api_keys.retain(|_, k| k.provider_id != provider_id);
        for prof in state.profiles_by_slug.values_mut() {
            prof.ordered_key_items.retain(|i| i.provider_id != provider_id);
        }
        refs
    };

    for kref in orphaned_refs {
        let _ = info.secrets.delete_secret(&kref);
    }
    if let Some(pool) = info.db_pool.read().await.as_ref() {
        db::delete_provider(pool, &provider_id)
            .await
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn upsert_api_key(
    info: State<'_, AppRuntimeInfo>,
    mut key: ApiKeyConfig,
    raw_secret: Option<String>,
) -> Result<ApiKeyConfig, String> {
    key.enforce_invariants();

    if let Some(sec) = raw_secret {
        let trimmed = sec.trim();
        if !trimmed.is_empty() && !trimmed.contains("...") {
            info.secrets
                .set_secret(&key.keychain_ref, trimmed)
                .map_err(|e| e.to_string())?;
        }
    }

    if let Some(pool) = info.db_pool.read().await.as_ref() {
        db::upsert_api_key(pool, &key)
            .await
            .map_err(|e| e.to_string())?;
    }

    let mut state = info.router_state.write().await;
    state.api_keys.insert(key.id.clone(), key.clone());
    Ok(key)
}

#[tauri::command]
pub async fn delete_api_key(
    info: State<'_, AppRuntimeInfo>,
    key_id: String,
) -> Result<(), String> {
    let keychain_ref = {
        let mut state = info.router_state.write().await;
        let removed = state.api_keys.remove(&key_id);
        for prof in state.profiles_by_slug.values_mut() {
            prof.ordered_key_items.retain(|i| i.key_id != key_id);
        }
        removed.map(|k| k.keychain_ref)
    };

    if let Some(kref) = keychain_ref {
        let _ = info.secrets.delete_secret(&kref);
    }
    if let Some(pool) = info.db_pool.read().await.as_ref() {
        db::delete_api_key(pool, &key_id)
            .await
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn upsert_routing_profile(
    info: State<'_, AppRuntimeInfo>,
    profile: RoutingProfile,
) -> Result<(), String> {
    if let Some(pool) = info.db_pool.read().await.as_ref() {
        db::upsert_routing_profile(pool, &profile)
            .await
            .map_err(|e| e.to_string())?;
    }
    let mut state = info.router_state.write().await;
    // Remove any previous slug mapping for the same profile ID before inserting updated slug
    state.profiles_by_slug.retain(|_, p| p.id != profile.id);
    state.profiles_by_slug.insert(profile.slug.clone(), profile);
    Ok(())
}

#[tauri::command]
pub async fn delete_routing_profile(
    info: State<'_, AppRuntimeInfo>,
    profile_id: String,
) -> Result<(), String> {
    {
        let mut state = info.router_state.write().await;
        state.profiles_by_slug.retain(|_, p| p.id != profile_id);
    }
    if let Some(pool) = info.db_pool.read().await.as_ref() {
        db::delete_routing_profile(pool, &profile_id)
            .await
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn export_backup(
    payload: BackupPayloadV3,
    mask_secrets: bool,
    password: Option<String>,
) -> Result<String, String> {
    let json = db::serialize_backup_json(&payload, mask_secrets).map_err(|e| e.to_string())?;
    match password {
        Some(p) if !p.is_empty() => {
            crate::keychain::encrypt_backup_with_password(&json, &p)
                .map_err(|e| e.to_string())
        }
        _ => Ok(json),
    }
}

/// Decrypt an AQR1-encrypted backup envelope with its password,
/// returning the plaintext JSON for the UI to parse.
#[tauri::command]
pub fn decrypt_backup(data: String, password: String) -> Result<String, String> {
    if !crate::keychain::is_encrypted_backup(&data) {
        // Plain JSON export: pass it through unchanged.
        return Ok(data.trim().to_string());
    }
    crate::keychain::decrypt_backup_with_password(&data, &password).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResponse {
    pub available: bool,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub notes: Option<String>,
    pub pub_date: Option<String>,
    pub status_message: String,
}

#[tauri::command]
pub async fn check_for_app_update(app: tauri::AppHandle) -> Result<UpdateCheckResponse, String> {
    use tauri_plugin_updater::UpdaterExt;

    let current_version = app.package_info().version.to_string();
    let updater = match app.updater() {
        Ok(u) => u,
        Err(e) => {
            return Ok(UpdateCheckResponse {
                available: false,
                current_version,
                latest_version: None,
                notes: None,
                pub_date: None,
                status_message: format!("التحديث التلقائي غير مُعدّ بعد في هذا البناء ({})", e),
            });
        }
    };

    match updater.check().await {
        Ok(Some(update)) => Ok(UpdateCheckResponse {
            available: true,
            current_version,
            latest_version: Some(update.version.clone()),
            notes: update.body.clone(),
            pub_date: update.date.map(|d| d.to_string()),
            status_message: format!("يتوفر إصدار جديد ({}) جاهز للتثبيت.", update.version),
        }),
        Ok(None) => Ok(UpdateCheckResponse {
            available: false,
            current_version,
            latest_version: None,
            notes: None,
            pub_date: None,
            status_message: "أنت تستخدم أحدث إصدار من موجّه الذكاء المحلي بالفعل.".to_string(),
        }),
        Err(e) => Err(format!("تعذر التحقق من التحديثات حالياً: {}", e)),
    }
}

#[tauri::command]
pub async fn install_app_update(app: tauri::AppHandle) -> Result<String, String> {
    use tauri_plugin_updater::UpdaterExt;

    let updater = app
        .updater()
        .map_err(|e| format!("تعذر تهيئة خدمة التحديث التلقائي: {}", e))?;

    if let Some(update) = updater
        .check()
        .await
        .map_err(|e| format!("تعذر التحقق من التحديث: {}", e))?
    {
        let ver = update.version.clone();
        update
            .download_and_install(|_chunk_len, _content_len| {}, || {})
            .await
            .map_err(|e| format!("فشل تنزيل أو تثبيت التحديث: {}", e))?;
        let _msg = format!("تم تثبيت الإصدار {} بنجاح.", ver);
        app.restart();
        #[allow(unreachable_code)]
        Ok(_msg)
    } else {
        Ok("لا يوجد تحديث جديد للتثبيت.".to_string())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DiagnosticsSnapshot {
    pub app_version: String,
    pub os: String,
    pub arch: String,
    pub active_port: u16,
    pub proxy_base_url: String,
    pub db_path: String,
    pub providers_count: usize,
    pub keys_count: usize,
    pub profiles_count: usize,
    pub autostart_enabled: bool,
    pub offline_assets_bundled: bool,
}

#[tauri::command]
pub async fn get_diagnostics_info(
    app: tauri::AppHandle,
    info: State<'_, AppRuntimeInfo>,
) -> Result<DiagnosticsSnapshot, String> {
    use tauri_plugin_autostart::ManagerExt;

    let port = info.active_port.load(Ordering::Relaxed);
    let st = info.router_state.read().await;
    let autostart_enabled = app.autolaunch().is_enabled().unwrap_or(false);

    Ok(DiagnosticsSnapshot {
        app_version: app.package_info().version.to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        active_port: port,
        proxy_base_url: format!("http://127.0.0.1:{}/v1", port),
        db_path: info.db_path_display.clone(),
        providers_count: st.providers.len(),
        keys_count: st.api_keys.len(),
        profiles_count: st.profiles_by_slug.len(),
        autostart_enabled,
        offline_assets_bundled: true,
    })
}

#[tauri::command]
pub fn get_autostart_enabled(app: tauri::AppHandle) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch()
        .is_enabled()
        .map_err(|e| format!("تعذر قراءة حالة التشغيل التلقائي: {}", e))
}

#[tauri::command]
pub fn set_autostart_enabled(app: tauri::AppHandle, enabled: bool) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    let manager = app.autolaunch();
    if enabled {
        manager
            .enable()
            .map_err(|e| format!("تعذر تفعيل التشغيل التلقائي مع النظام: {}", e))?;
    } else {
        manager
            .disable()
            .map_err(|e| format!("تعذر إيقاف التشغيل التلقائي مع النظام: {}", e))?;
    }
    Ok(manager.is_enabled().unwrap_or(enabled))
}

#[tauri::command]
pub async fn get_usage_analytics(
    info: State<'_, AppRuntimeInfo>,
) -> Result<db::UsageAnalyticsSnapshot, String> {
    let pool_guard = info.db_pool.read().await;
    if let Some(pool) = pool_guard.as_ref() {
        db::query_usage_analytics(pool)
            .await
            .map_err(|e| format!("تعذر قراءة سجل الاستهلاك من SQLite: {}", e))
    } else {
        Ok(db::UsageAnalyticsSnapshot::default())
    }
}

#[tauri::command]
pub async fn query_ledger(
    info: State<'_, AppRuntimeInfo>,
    filters: db::LedgerFilters,
    page: i64,
    page_size: i64,
) -> Result<db::LedgerPage, String> {
    let pool_guard = info.db_pool.read().await;
    if let Some(pool) = pool_guard.as_ref() {
        db::query_ledger(pool, &filters, page, page_size)
            .await
            .map_err(|e| format!("تعذر الاستعلام عن سجل الطلبات: {}", e))
    } else {
        Ok(db::LedgerPage {
            rows: vec![],
            total: 0,
            page: page.max(1),
            page_size: page_size.clamp(1, 200),
        })
    }
}

#[tauri::command]
pub async fn export_ledger_csv(
    info: State<'_, AppRuntimeInfo>,
    filters: db::LedgerFilters,
) -> Result<String, String> {
    let pool_guard = info.db_pool.read().await;
    if let Some(pool) = pool_guard.as_ref() {
        db::export_ledger_csv(pool, &filters)
            .await
            .map_err(|e| format!("تعذر تصدير سجل الطلبات: {}", e))
    } else {
        Ok(String::new())
    }
}
