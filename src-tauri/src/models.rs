#![allow(dead_code)]
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BillingTag {
    Free,
    Paid,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RequirementType {
    NoCard,
    CardRequired,
    CustomTerms,
    GeoRestricted,
    Paid,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MultiKeyPolicy {
    Allowed,
    Prohibited,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CapAction {
    StopAndFailover,
    WarnOnly,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BucketStatus {
    #[default]
    Healthy,
    SoftCooldown,
    HardExhausted,
    BudgetCapped,
    ErrorDisabled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderDef {
    pub id: String,
    pub name: String,
    pub category: String,
    pub billing_mode: BillingTag,
    pub req_type: RequirementType,
    pub req_details: String,
    pub safe_procedure: String,
    pub traps: Vec<String>,
    pub multi_key_policy: MultiKeyPolicy,
    pub multi_key_note: String,
    pub base_url: String,
    pub reset_timezone: String,
    pub trains_on_free_data: bool,
    pub is_enabled: bool,
    /// Upstream wire protocol: "openai" (default), "anthropic" or "gemini".
    #[serde(default = "default_protocol")]
    pub protocol: String,
}

fn default_protocol() -> String {
    "openai".into()
}

/// Per-model quota inside a single API key. Some providers (e.g. Google Gemini)
/// grant each model its own separate daily/minute quotas on the same key, so a
/// key can carry independent limits and independent cooldown state per model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelQuota {
    #[serde(default)]
    pub rpm_limit: Option<i64>,
    #[serde(default)]
    pub rpd_limit: Option<i64>,
    #[serde(default)]
    pub tpm_limit: Option<i64>,
    #[serde(default)]
    pub tpd_limit: Option<i64>,
    #[serde(default)]
    pub status: BucketStatus,
    #[serde(default)]
    pub cooldown_until_utc: Option<String>,
    #[serde(default)]
    pub used_requests_today: i64,
    #[serde(default)]
    pub used_tokens_today: i64,
    #[serde(default)]
    pub last_reset_date: Option<String>,
}

impl Default for ModelQuota {
    fn default() -> Self {
        Self {
            rpm_limit: None,
            rpd_limit: None,
            tpm_limit: None,
            tpd_limit: None,
            status: BucketStatus::Healthy,
            cooldown_until_utc: None,
            used_requests_today: 0,
            used_tokens_today: 0,
            last_reset_date: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyConfig {
    pub id: String,
    pub provider_id: String,
    pub key_name: String,
    pub billing_tag: BillingTag,
    pub keychain_ref: String,
    pub secret_masked: String,
    /// Enforced true for all Free keys so $0.00 is ever charged even on card-required providers.
    pub zero_charge_guard: bool,
    /// Safety stop margin for free keys (e.g. 0.95 = hard stop at 95% of free quota).
    pub zero_charge_hard_stop_pct: f64,
    pub rpm_limit: Option<i64>,
    pub rpd_limit: Option<i64>,
    pub tpm_limit: Option<i64>,
    pub tpd_limit: Option<i64>,
    pub monthly_budget_usd: f64,
    pub daily_budget_usd: f64,
    pub input_price_per_1m_usd: f64,
    pub output_price_per_1m_usd: f64,
    pub cap_action: CapAction,
    pub status: BucketStatus,
    pub cooldown_until_utc: Option<String>,
    pub used_requests_today: i64,
    pub used_tokens_today: i64,
    pub spent_today_usd: f64,
    pub spent_month_usd: f64,
    pub last_reset_date: Option<String>,
    pub last_reset_month: Option<String>,
    pub is_enabled: bool,
    /// Optional per-model quota overrides on this key (remote_model_id -> limits).
    /// Empty means the key-level limits apply to every model.
    #[serde(default)]
    pub model_limits: HashMap<String, ModelQuota>,
}

impl ApiKeyConfig {
    /// Enforce strict Zero-Charge ($0.00) invariants for Free keys.
    pub fn enforce_invariants(&mut self) {
        if self.billing_tag == BillingTag::Free {
            self.zero_charge_guard = true;
            self.cap_action = CapAction::StopAndFailover;
            self.monthly_budget_usd = 0.0;
            self.daily_budget_usd = 0.0;
            self.input_price_per_1m_usd = 0.0;
            self.output_price_per_1m_usd = 0.0;
            if self.zero_charge_hard_stop_pct <= 0.0 || self.zero_charge_hard_stop_pct > 1.0 {
                self.zero_charge_hard_stop_pct = 0.95;
            }
        }
    }
}

/// Legacy single-account struct kept for backwards compatibility with Stage 1 modules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderAccount {
    pub id: String,
    pub name: String,
    pub provider_type: String,
    pub base_url: String,
    pub keychain_ref: String,
    pub reset_timezone: String,
    pub trains_on_free_data: bool,
    pub is_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaBucket {
    pub id: String,
    pub account_id: String,
    pub bucket_name: String,
    pub scope_type: String,
    pub rpm_limit: Option<i64>,
    pub rpd_limit: Option<i64>,
    pub tpm_limit: Option<i64>,
    pub tpd_limit: Option<i64>,
    pub status: BucketStatus,
    pub cooldown_until_utc: Option<String>,
    pub used_requests_today: i64,
    pub used_tokens_today: i64,
    pub last_reset_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModelCapabilities {
    pub text: bool,
    pub vision: bool,
    pub image_gen: bool,
    pub video: bool,
    pub audio_in: bool,
    pub audio_out: bool,
    pub tools: bool,
    pub reasoning: bool,
    pub json: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModelTraits {
    pub coding: bool,
    pub fast: bool,
    pub realtime: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelEntry {
    pub id: String,
    pub account_id: String,
    pub bucket_id: String,
    pub remote_model_id: String,
    pub display_name: String,
    pub is_selected: bool,
    pub capabilities: ModelCapabilities,
    pub traits: ModelTraits,
    pub context_window: i64,
    pub max_output_tokens: Option<i64>,
    pub capability_source: String,
    pub is_verified_caps: bool,
    pub trains_on_free_data: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModelFilterQuery {
    pub tags: Vec<String>,
    pub match_all: bool,
    pub min_context_window: i64,
    pub no_training_only: bool,
    pub only_selected: bool,
    pub billing_filter: Option<BillingTag>,
    pub search_text: Option<String>,
}

/// Ordered routing list entry bound to a specific (provider_id, key_id, remote_model_id)
/// Allows repeating the exact same model 10+ times across different providers or keys.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileKeyItem {
    pub id: String,
    pub provider_id: String,
    pub key_id: String,
    pub remote_model_id: String,
    pub display_name: String,
    pub capabilities: ModelCapabilities,
    pub context_window: i64,
    pub is_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingProfile {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub filter_tags: Vec<String>,
    pub min_context_window: i64,
    pub enforce_filter_mode: String,
    pub no_consecutive_prov: bool,
    pub strict_unique_prov: bool,
    pub no_training_only: bool,
    pub ttft_timeout_ms: u64,
    pub ordered_model_ids: Vec<String>,
    pub ordered_key_items: Vec<ProfileKeyItem>,
}

/// A model alias: apps may call the proxy with `alias` as the model name and
/// get routed through the list identified by `target_slug` (full failover).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelAlias {
    pub alias: String,
    pub target_slug: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageRecord {
    pub profile_slug: String,
    pub app_id: Option<String>,
    pub provider_id: String,
    pub key_id: String,
    pub billing_tag: BillingTag,
    pub remote_model_id: String,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub computed_cost_usd: f64,
    pub estimated_saved_usd: f64,
    pub latency_ms: i64,
    pub http_status: u16,
    pub failover_triggered: bool,
}

/// JSON Backup format compatible with the frontend Export/Import modal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupPayloadV3 {
    pub app: String,
    pub version: u32,
    pub exported_at: String,
    pub providers: Vec<ProviderDef>,
    pub keys: Vec<ApiKeyConfig>,
    pub lists: Vec<RoutingProfile>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_key(tag: BillingTag) -> ApiKeyConfig {
        ApiKeyConfig {
            id: "k-test".into(),
            provider_id: "p-test".into(),
            key_name: "Test Key".into(),
            billing_tag: tag,
            keychain_ref: "ref-test".into(),
model_limits: HashMap::new(),
            secret_masked: "sk-...1234".into(),
            zero_charge_guard: false,
            zero_charge_hard_stop_pct: 1.5,
            rpm_limit: Some(30),
            rpd_limit: Some(1000),
            tpm_limit: None,
            tpd_limit: None,
            monthly_budget_usd: 25.0,
            daily_budget_usd: 5.0,
            input_price_per_1m_usd: 2.5,
            output_price_per_1m_usd: 10.0,
            cap_action: CapAction::WarnOnly,
            status: BucketStatus::Healthy,
            cooldown_until_utc: None,
            used_requests_today: 0,
            used_tokens_today: 0,
            spent_today_usd: 0.0,
            spent_month_usd: 0.0,
            last_reset_date: None,
            last_reset_month: None,
            is_enabled: true,
        }
    }

    #[test]
    fn free_key_enforce_invariants_locks_zero_charge_and_failover() {
        let mut key = sample_key(BillingTag::Free);
        key.enforce_invariants();

        assert!(key.zero_charge_guard);
        assert_eq!(key.cap_action, CapAction::StopAndFailover);
        assert_eq!(key.monthly_budget_usd, 0.0);
        assert_eq!(key.daily_budget_usd, 0.0);
        assert_eq!(key.input_price_per_1m_usd, 0.0);
        assert_eq!(key.output_price_per_1m_usd, 0.0);
        assert!((key.zero_charge_hard_stop_pct - 0.95).abs() < f64::EPSILON);
    }

    #[test]
    fn paid_key_preserves_custom_budget_and_warn_action() {
        let mut key = sample_key(BillingTag::Paid);
        key.enforce_invariants();

        assert!(!key.zero_charge_guard);
        assert_eq!(key.cap_action, CapAction::WarnOnly);
        assert!((key.monthly_budget_usd - 25.0).abs() < f64::EPSILON);
        assert!((key.daily_budget_usd - 5.0).abs() < f64::EPSILON);
        assert!((key.input_price_per_1m_usd - 2.5).abs() < f64::EPSILON);
    }
}
