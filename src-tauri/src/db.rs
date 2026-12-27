use serde::{Deserialize, Serialize};
use crate::models::{
    ApiKeyConfig, BackupPayloadV3, BillingTag, BucketStatus, CapAction, ModelCapabilities,
    ModelAlias, MultiKeyPolicy, ProfileKeyItem, ProviderDef, RequirementType, RoutingProfile,
    UsageRecord,
};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::collections::HashMap;
use std::path::Path;

pub async fn init_db(db_path: &Path) -> Result<SqlitePool, sqlx::Error> {
    if let Some(parent) = db_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let opts = SqliteConnectOptions::new()
        .filename(db_path)
        .create_if_missing(true)
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(opts)
        .await?;

    let m001 = include_str!("../migrations/001_init.sql");
    sqlx::raw_sql(m001).execute(&pool).await?;

    let m002 = include_str!("../migrations/002_multi_key_billing_and_zero_charge.sql");
    sqlx::raw_sql(m002).execute(&pool).await?;

    let m003 = include_str!("../migrations/003_per_model_quotas.sql");
    sqlx::raw_sql(m003).execute(&pool).await?;

    let m004 = include_str!("../migrations/004_model_aliases.sql");
    sqlx::raw_sql(m004).execute(&pool).await?;

    let m005 = include_str!("../migrations/005_provider_protocols.sql");
    sqlx::raw_sql(m005).execute(&pool).await?;

    Ok(pool)
}

fn billing_to_str(b: &BillingTag) -> &'static str {
    match b {
        BillingTag::Free => "free",
        BillingTag::Paid => "paid",
    }
}

fn str_to_billing(s: &str) -> BillingTag {
    match s {
        "paid" => BillingTag::Paid,
        _ => BillingTag::Free,
    }
}

fn req_type_to_str(r: &RequirementType) -> &'static str {
    match r {
        RequirementType::NoCard => "no_card",
        RequirementType::CardRequired => "card_required",
        RequirementType::CustomTerms => "custom_terms",
        RequirementType::GeoRestricted => "geo_restricted",
        RequirementType::Paid => "paid",
    }
}

fn str_to_req_type(s: &str) -> RequirementType {
    match s {
        "card_required" => RequirementType::CardRequired,
        "custom_terms" => RequirementType::CustomTerms,
        "geo_restricted" => RequirementType::GeoRestricted,
        "paid" => RequirementType::Paid,
        _ => RequirementType::NoCard,
    }
}

fn multi_key_to_str(m: &MultiKeyPolicy) -> &'static str {
    match m {
        MultiKeyPolicy::Prohibited => "prohibited",
        MultiKeyPolicy::Allowed => "allowed",
    }
}

fn str_to_multi_key(s: &str) -> MultiKeyPolicy {
    match s {
        "prohibited" => MultiKeyPolicy::Prohibited,
        _ => MultiKeyPolicy::Allowed,
    }
}

fn cap_action_to_str(c: &CapAction) -> &'static str {
    match c {
        CapAction::WarnOnly => "warn_only",
        CapAction::StopAndFailover => "stop_and_failover",
    }
}

fn str_to_cap_action(s: &str) -> CapAction {
    match s {
        "warn_only" => CapAction::WarnOnly,
        _ => CapAction::StopAndFailover,
    }
}

fn status_to_str(st: &BucketStatus) -> &'static str {
    match st {
        BucketStatus::Healthy => "healthy",
        BucketStatus::SoftCooldown => "soft_cooldown",
        BucketStatus::HardExhausted => "hard_exhausted",
        BucketStatus::BudgetCapped => "budget_capped",
        BucketStatus::ErrorDisabled => "error_disabled",
    }
}

fn str_to_status(s: &str) -> BucketStatus {
    match s {
        "soft_cooldown" => BucketStatus::SoftCooldown,
        "hard_exhausted" => BucketStatus::HardExhausted,
        "budget_capped" => BucketStatus::BudgetCapped,
        "error_disabled" => BucketStatus::ErrorDisabled,
        _ => BucketStatus::Healthy,
    }
}

/// Upsert a provider definition into SQLite
pub async fn upsert_provider(pool: &SqlitePool, p: &ProviderDef) -> Result<(), sqlx::Error> {
    let traps_json = serde_json::to_string(&p.traps).unwrap_or_else(|_| "[]".to_string());
    sqlx::query(
        r#"
        INSERT INTO providers (
            id, name, category, billing_mode, req_type, req_details, safe_procedure,
            traps_json, multi_key_policy, multi_key_note, base_url, reset_timezone,
            trains_on_free_data, is_enabled, protocol, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, datetime('now'))
        ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            category = excluded.category,
            billing_mode = excluded.billing_mode,
            req_type = excluded.req_type,
            req_details = excluded.req_details,
            safe_procedure = excluded.safe_procedure,
            traps_json = excluded.traps_json,
            multi_key_policy = excluded.multi_key_policy,
            multi_key_note = excluded.multi_key_note,
            base_url = excluded.base_url,
            reset_timezone = excluded.reset_timezone,
            trains_on_free_data = excluded.trains_on_free_data,
            is_enabled = excluded.is_enabled,
            protocol = excluded.protocol,
            updated_at = datetime('now')
        "#,
    )
    .bind(&p.id)
    .bind(&p.name)
    .bind(&p.category)
    .bind(billing_to_str(&p.billing_mode))
    .bind(req_type_to_str(&p.req_type))
    .bind(&p.req_details)
    .bind(&p.safe_procedure)
    .bind(&traps_json)
    .bind(multi_key_to_str(&p.multi_key_policy))
    .bind(&p.multi_key_note)
    .bind(&p.base_url)
    .bind(&p.reset_timezone)
    .bind(if p.trains_on_free_data { 1 } else { 0 })
    .bind(if p.is_enabled { 1 } else { 0 })
    .bind(&p.protocol)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_provider(pool: &SqlitePool, provider_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM providers WHERE id = ?1")
        .bind(provider_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Upsert an API key config (strictly enforcing $0.00 invariants for Free keys)
pub async fn upsert_api_key(pool: &SqlitePool, key: &ApiKeyConfig) -> Result<(), sqlx::Error> {
    let mut k = key.clone();
    k.enforce_invariants();

    sqlx::query(
        r#"
        INSERT INTO api_keys (
            id, provider_id, key_name, billing_tag, keychain_ref, secret_masked,
            zero_charge_guard, zero_charge_hard_stop_pct,
            rpm_limit, rpd_limit, tpm_limit, tpd_limit,
            monthly_budget_usd, daily_budget_usd, input_price_per_1m_usd, output_price_per_1m_usd,
            cap_action, status, cooldown_until_utc,
            used_requests_today, used_tokens_today, spent_today_usd, spent_month_usd,
            last_reset_date, last_reset_month, is_enabled, model_limits_json
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12,
            ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27
        )
        ON CONFLICT(id) DO UPDATE SET
            provider_id = excluded.provider_id,
            key_name = excluded.key_name,
            billing_tag = excluded.billing_tag,
            keychain_ref = excluded.keychain_ref,
            secret_masked = excluded.secret_masked,
            zero_charge_guard = excluded.zero_charge_guard,
            zero_charge_hard_stop_pct = excluded.zero_charge_hard_stop_pct,
            rpm_limit = excluded.rpm_limit,
            rpd_limit = excluded.rpd_limit,
            tpm_limit = excluded.tpm_limit,
            tpd_limit = excluded.tpd_limit,
            monthly_budget_usd = excluded.monthly_budget_usd,
            daily_budget_usd = excluded.daily_budget_usd,
            input_price_per_1m_usd = excluded.input_price_per_1m_usd,
            output_price_per_1m_usd = excluded.output_price_per_1m_usd,
            cap_action = excluded.cap_action,
            status = excluded.status,
            cooldown_until_utc = excluded.cooldown_until_utc,
            used_requests_today = excluded.used_requests_today,
            used_tokens_today = excluded.used_tokens_today,
            spent_today_usd = excluded.spent_today_usd,
            spent_month_usd = excluded.spent_month_usd,
            last_reset_date = excluded.last_reset_date,
            last_reset_month = excluded.last_reset_month,
            is_enabled = excluded.is_enabled,
            model_limits_json = excluded.model_limits_json
        "#,
    )
    .bind(&k.id)
    .bind(&k.provider_id)
    .bind(&k.key_name)
    .bind(billing_to_str(&k.billing_tag))
    .bind(&k.keychain_ref)
    .bind(&k.secret_masked)
    .bind(if k.zero_charge_guard { 1 } else { 0 })
    .bind(k.zero_charge_hard_stop_pct)
    .bind(k.rpm_limit)
    .bind(k.rpd_limit)
    .bind(k.tpm_limit)
    .bind(k.tpd_limit)
    .bind(k.monthly_budget_usd)
    .bind(k.daily_budget_usd)
    .bind(k.input_price_per_1m_usd)
    .bind(k.output_price_per_1m_usd)
    .bind(cap_action_to_str(&k.cap_action))
    .bind(status_to_str(&k.status))
    .bind(&k.cooldown_until_utc)
    .bind(k.used_requests_today)
    .bind(k.used_tokens_today)
    .bind(k.spent_today_usd)
    .bind(k.spent_month_usd)
    .bind(&k.last_reset_date)
    .bind(&k.last_reset_month)
    .bind(if k.is_enabled { 1 } else { 0 })
    .bind(
        serde_json::to_string(&k.model_limits).unwrap_or_else(|_| "{}".to_string()),
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_api_key(pool: &SqlitePool, key_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM api_keys WHERE id = ?1")
        .bind(key_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Transactional upsert of a routing profile and its ordered multi-key items
pub async fn upsert_routing_profile(
    pool: &SqlitePool,
    profile: &RoutingProfile,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    let tags_json = serde_json::to_string(&profile.filter_tags).unwrap_or_else(|_| "[]".to_string());

    sqlx::query(
        r#"
        INSERT INTO routing_profiles (
            id, slug, title, filter_tags_json, min_context_window, enforce_filter_mode,
            no_consecutive_prov, strict_unique_prov, no_training_only, ttft_timeout_ms
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
        ON CONFLICT(id) DO UPDATE SET
            slug = excluded.slug,
            title = excluded.title,
            filter_tags_json = excluded.filter_tags_json,
            min_context_window = excluded.min_context_window,
            enforce_filter_mode = excluded.enforce_filter_mode,
            no_consecutive_prov = excluded.no_consecutive_prov,
            strict_unique_prov = excluded.strict_unique_prov,
            no_training_only = excluded.no_training_only,
            ttft_timeout_ms = excluded.ttft_timeout_ms
        "#,
    )
    .bind(&profile.id)
    .bind(&profile.slug)
    .bind(&profile.title)
    .bind(&tags_json)
    .bind(profile.min_context_window)
    .bind(&profile.enforce_filter_mode)
    .bind(if profile.no_consecutive_prov { 1 } else { 0 })
    .bind(if profile.strict_unique_prov { 1 } else { 0 })
    .bind(if profile.no_training_only { 1 } else { 0 })
    .bind(profile.ttft_timeout_ms as i64)
    .execute(&mut *tx)
    .await?;

    sqlx::query("DELETE FROM profile_key_items WHERE profile_id = ?1")
        .bind(&profile.id)
        .execute(&mut *tx)
        .await?;

    for (idx, item) in profile.ordered_key_items.iter().enumerate() {
        sqlx::query(
            r#"
            INSERT INTO profile_key_items (
                id, profile_id, provider_id, key_id, remote_model_id, display_name,
                priority_order, is_enabled
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#,
        )
        .bind(&item.id)
        .bind(&profile.id)
        .bind(&item.provider_id)
        .bind(&item.key_id)
        .bind(&item.remote_model_id)
        .bind(&item.display_name)
        .bind((idx + 1) as f64)
        .bind(if item.is_enabled { 1 } else { 0 })
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}

pub async fn delete_routing_profile(pool: &SqlitePool, profile_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM routing_profiles WHERE id = ?1")
        .bind(profile_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Hydrate full providers, API keys, and ordered routing profiles from SQLite
pub async fn load_full_state(
    pool: &SqlitePool,
) -> Result<(Vec<ProviderDef>, Vec<ApiKeyConfig>, Vec<RoutingProfile>), sqlx::Error> {
    let prov_rows = sqlx::query(
        r#"
        SELECT id, name, category, billing_mode, req_type, req_details, safe_procedure,
               traps_json, multi_key_policy, multi_key_note, base_url, reset_timezone,
               trains_on_free_data, is_enabled
        FROM providers ORDER BY created_at ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut providers = Vec::with_capacity(prov_rows.len());
    for r in prov_rows {
        let traps_str: String = r.try_get("traps_json").unwrap_or_else(|_| "[]".into());
        let traps: Vec<String> = serde_json::from_str(&traps_str).unwrap_or_default();
        providers.push(ProviderDef {
            id: r.try_get("id")?,
            name: r.try_get("name")?,
            category: r.try_get("category")?,
            billing_mode: str_to_billing(r.try_get::<String, _>("billing_mode")?.as_str()),
            req_type: str_to_req_type(r.try_get::<String, _>("req_type")?.as_str()),
            req_details: r.try_get("req_details")?,
            safe_procedure: r.try_get("safe_procedure")?,
            traps,
            multi_key_policy: str_to_multi_key(r.try_get::<String, _>("multi_key_policy")?.as_str()),
            multi_key_note: r.try_get("multi_key_note")?,
            base_url: r.try_get("base_url")?,
            reset_timezone: r.try_get("reset_timezone")?,
            trains_on_free_data: r.try_get::<i64, _>("trains_on_free_data")? != 0,
            is_enabled: r.try_get::<i64, _>("is_enabled")? != 0,
            protocol: r
                .try_get::<String, _>("protocol")
                .unwrap_or_else(|_| "openai".into()),
        });
    }

    let key_rows = sqlx::query(
        r#"
        SELECT id, provider_id, key_name, billing_tag, keychain_ref, secret_masked,
               zero_charge_guard, zero_charge_hard_stop_pct, rpm_limit, rpd_limit,
               tpm_limit, tpd_limit, monthly_budget_usd, daily_budget_usd,
               input_price_per_1m_usd, output_price_per_1m_usd, cap_action, status,
               cooldown_until_utc, used_requests_today, used_tokens_today,
               spent_today_usd, spent_month_usd, last_reset_date, last_reset_month, is_enabled,
               model_limits_json
        FROM api_keys ORDER BY created_at ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut keys = Vec::with_capacity(key_rows.len());
    for r in key_rows {
        let mut cfg = ApiKeyConfig {
            id: r.try_get("id")?,
            provider_id: r.try_get("provider_id")?,
            key_name: r.try_get("key_name")?,
            billing_tag: str_to_billing(r.try_get::<String, _>("billing_tag")?.as_str()),
            keychain_ref: r.try_get("keychain_ref")?,
            secret_masked: r.try_get("secret_masked")?,
            zero_charge_guard: r.try_get::<i64, _>("zero_charge_guard")? != 0,
            zero_charge_hard_stop_pct: r.try_get("zero_charge_hard_stop_pct")?,
            rpm_limit: r.try_get("rpm_limit")?,
            rpd_limit: r.try_get("rpd_limit")?,
            tpm_limit: r.try_get("tpm_limit")?,
            tpd_limit: r.try_get("tpd_limit")?,
            monthly_budget_usd: r.try_get("monthly_budget_usd")?,
            daily_budget_usd: r.try_get("daily_budget_usd")?,
            input_price_per_1m_usd: r.try_get("input_price_per_1m_usd")?,
            output_price_per_1m_usd: r.try_get("output_price_per_1m_usd")?,
            cap_action: str_to_cap_action(r.try_get::<String, _>("cap_action")?.as_str()),
            status: str_to_status(r.try_get::<String, _>("status")?.as_str()),
            cooldown_until_utc: r.try_get("cooldown_until_utc")?,
            used_requests_today: r.try_get("used_requests_today")?,
            used_tokens_today: r.try_get("used_tokens_today")?,
            spent_today_usd: r.try_get("spent_today_usd")?,
            spent_month_usd: r.try_get("spent_month_usd")?,
            last_reset_date: r.try_get("last_reset_date")?,
            last_reset_month: r.try_get("last_reset_month")?,
            is_enabled: r.try_get::<i64, _>("is_enabled")? != 0,
            model_limits: serde_json::from_str::<HashMap<String, crate::models::ModelQuota>>(
                &r.try_get::<String, _>("model_limits_json").unwrap_or_else(|_| "{}".into()),
            )
            .unwrap_or_default(),
        };
        cfg.enforce_invariants();
        keys.push(cfg);
    }

    // Merge live per-model runtime counters/status over the static limits.
    let model_usage_rows = sqlx::query(
        r#"
        SELECT key_id, remote_model_id, status, cooldown_until_utc,
               used_requests_today, used_tokens_today, last_reset_date
        FROM api_key_model_usage
        "#,
    )
    .fetch_all(pool)
    .await?;
    for r in model_usage_rows {
        let kid: String = r.try_get("key_id")?;
        let mid: String = r.try_get("remote_model_id")?;
        if let Some(key) = keys.iter_mut().find(|k| k.id == kid) {
            let mq = key.model_limits.entry(mid).or_default();
            mq.status = str_to_status(r.try_get::<String, _>("status")?.as_str());
            mq.cooldown_until_utc = r.try_get("cooldown_until_utc")?;
            mq.used_requests_today = r.try_get("used_requests_today")?;
            mq.used_tokens_today = r.try_get("used_tokens_today")?;
            mq.last_reset_date = r.try_get("last_reset_date")?;
        }
    }

    let item_rows = sqlx::query(
        r#"
        SELECT id, profile_id, provider_id, key_id, remote_model_id, display_name, is_enabled
        FROM profile_key_items ORDER BY priority_order ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut items_by_profile: HashMap<String, Vec<ProfileKeyItem>> = HashMap::new();
    for r in item_rows {
        let pid: String = r.try_get("profile_id")?;
        let remote_id: String = r.try_get("remote_model_id")?;
        let (caps, _traits, ctx) = crate::discovery::infer_capabilities_from_id(&remote_id);
        items_by_profile.entry(pid).or_default().push(ProfileKeyItem {
            id: r.try_get("id")?,
            provider_id: r.try_get("provider_id")?,
            key_id: r.try_get("key_id")?,
            remote_model_id: remote_id,
            display_name: r.try_get("display_name")?,
            capabilities: ModelCapabilities { ..caps },
            context_window: ctx,
            is_enabled: r.try_get::<i64, _>("is_enabled")? != 0,
        });
    }

    let prof_rows = sqlx::query(
        r#"
        SELECT id, slug, title, filter_tags_json, min_context_window, enforce_filter_mode,
               no_consecutive_prov, strict_unique_prov, no_training_only, ttft_timeout_ms
        FROM routing_profiles ORDER BY id ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut profiles = Vec::with_capacity(prof_rows.len());
    for r in prof_rows {
        let id: String = r.try_get("id")?;
        let tags_str: String = r.try_get("filter_tags_json").unwrap_or_else(|_| "[]".into());
        let filter_tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
        profiles.push(RoutingProfile {
            ordered_key_items: items_by_profile.remove(&id).unwrap_or_default(),
            id,
            slug: r.try_get("slug")?,
            title: r.try_get("title")?,
            filter_tags,
            min_context_window: r.try_get("min_context_window")?,
            enforce_filter_mode: r.try_get("enforce_filter_mode")?,
            no_consecutive_prov: r.try_get::<i64, _>("no_consecutive_prov")? != 0,
            strict_unique_prov: r.try_get::<i64, _>("strict_unique_prov")? != 0,
            no_training_only: r.try_get::<i64, _>("no_training_only")? != 0,
            ttft_timeout_ms: r.try_get::<i64, _>("ttft_timeout_ms")?.max(1000) as u64,
            ordered_model_ids: vec![],
        });
    }

    Ok((providers, keys, profiles))
}

/// Persist a single request usage record for per-model / key / provider / app analytics
pub async fn record_usage_ledger(pool: &SqlitePool, rec: &UsageRecord) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO usage_ledger (
            profile_slug, app_id, provider_id, key_id, billing_tag, remote_model_id,
            prompt_tokens, completion_tokens, computed_cost_usd, estimated_saved_usd,
            latency_ms, http_status, failover_triggered
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
        "#,
    )
    .bind(&rec.profile_slug)
    .bind(&rec.app_id)
    .bind(&rec.provider_id)
    .bind(&rec.key_id)
    .bind(billing_to_str(&rec.billing_tag))
    .bind(&rec.remote_model_id)
    .bind(rec.prompt_tokens)
    .bind(rec.completion_tokens)
    .bind(rec.computed_cost_usd)
    .bind(rec.estimated_saved_usd)
    .bind(rec.latency_ms)
    .bind(rec.http_status as i64)
    .bind(if rec.failover_triggered { 1 } else { 0 })
    .execute(pool)
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Request ledger viewer: paginated, filterable rows from usage_ledger.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct LedgerRow {
    pub id: i64,
    pub timestamp_utc: String,
    pub profile_slug: String,
    pub app_id: Option<String>,
    pub provider_id: String,
    pub key_id: String,
    pub billing_tag: String,
    pub remote_model_id: String,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub computed_cost_usd: f64,
    pub estimated_saved_usd: f64,
    pub latency_ms: i64,
    pub http_status: i64,
    pub failover_triggered: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LedgerFilters {
    pub provider_id: Option<String>,
    pub app_id: Option<String>,
    pub key_id: Option<String>,
    pub remote_model_id: Option<String>,
    /// When true only rows with http_status >= 400 are returned.
    pub errors_only: Option<bool>,
    /// Inclusive lower bound, e.g. "2026-01-01" (compared lexically, SQLite TEXT dates).
    pub from_utc: Option<String>,
    /// Inclusive upper bound, e.g. "2026-01-31" (a date covers the whole day: "T23:59" is appended by the caller if needed).
    pub to_utc: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LedgerPage {
    pub rows: Vec<LedgerRow>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}

fn push_ledger_where<'a>(qb: &mut sqlx::QueryBuilder<'a, sqlx::Sqlite>, f: &LedgerFilters)
where
    sqlx::Sqlite: 'a,
{
    if let Some(v) = f.provider_id.as_deref().filter(|v| !v.is_empty()) {
        qb.push(" AND provider_id = ");
        qb.push_bind(v.to_string());
    }
    if let Some(v) = f.app_id.as_deref().filter(|v| !v.is_empty()) {
        qb.push(" AND app_id = ");
        qb.push_bind(v.to_string());
    }
    if let Some(v) = f.key_id.as_deref().filter(|v| !v.is_empty()) {
        qb.push(" AND key_id = ");
        qb.push_bind(v.to_string());
    }
    if let Some(v) = f.remote_model_id.as_deref().filter(|v| !v.is_empty()) {
        qb.push(" AND remote_model_id LIKE '%' || ");
        qb.push_bind(v.to_string());
        qb.push(" || '%'");
    }
    if f.errors_only.unwrap_or(false) {
        qb.push(" AND http_status >= 400");
    }
    if let Some(v) = f.from_utc.as_deref().filter(|v| !v.is_empty()) {
        qb.push(" AND timestamp_utc >= ");
        qb.push_bind(v.to_string());
    }
    if let Some(v) = f.to_utc.as_deref().filter(|v| !v.is_empty()) {
        qb.push(" AND timestamp_utc <= ");
        qb.push_bind(v.to_string());
    }
}

/// Paginated, filterable request ledger (newest first).
pub async fn query_ledger(
    pool: &SqlitePool,
    filters: &LedgerFilters,
    page: i64,
    page_size: i64,
) -> Result<LedgerPage, sqlx::Error> {
    let page = page.max(1);
    let page_size = page_size.clamp(1, 200);

    let mut count_qb = sqlx::QueryBuilder::<sqlx::Sqlite>::new(
        "SELECT COUNT(*) AS n FROM usage_ledger WHERE 1 = 1",
    );
    push_ledger_where(&mut count_qb, filters);
    let total: i64 = count_qb
        .build()
        .fetch_one(pool)
        .await?
        .try_get("n")?;

    let mut qb = sqlx::QueryBuilder::<sqlx::Sqlite>::new(
        "SELECT id, timestamp_utc, profile_slug, app_id, provider_id, key_id, billing_tag, \
         remote_model_id, prompt_tokens, completion_tokens, computed_cost_usd, \
         estimated_saved_usd, latency_ms, http_status, failover_triggered \
         FROM usage_ledger WHERE 1 = 1",
    );
    push_ledger_where(&mut qb, filters);
    qb.push(" ORDER BY id DESC LIMIT ");
    qb.push_bind(page_size);
    qb.push(" OFFSET ");
    qb.push_bind((page - 1) * page_size);

    let rows = qb.build().fetch_all(pool).await?;
    let ledger: Vec<LedgerRow> = rows
        .iter()
        .map(|r| LedgerRow {
            id: r.try_get("id").unwrap_or(0),
            timestamp_utc: r.try_get("timestamp_utc").unwrap_or_default(),
            profile_slug: r.try_get("profile_slug").unwrap_or_default(),
            app_id: r.try_get("app_id").ok(),
            provider_id: r.try_get("provider_id").unwrap_or_default(),
            key_id: r.try_get("key_id").unwrap_or_default(),
            billing_tag: r.try_get("billing_tag").unwrap_or_default(),
            remote_model_id: r.try_get("remote_model_id").unwrap_or_default(),
            prompt_tokens: r.try_get("prompt_tokens").unwrap_or(0),
            completion_tokens: r.try_get("completion_tokens").unwrap_or(0),
            computed_cost_usd: r.try_get("computed_cost_usd").unwrap_or(0.0),
            estimated_saved_usd: r.try_get("estimated_saved_usd").unwrap_or(0.0),
            latency_ms: r.try_get("latency_ms").unwrap_or(0),
            http_status: r.try_get("http_status").unwrap_or(200),
            failover_triggered: r.try_get::<i64, _>("failover_triggered").unwrap_or(0) != 0,
        })
        .collect();

    Ok(LedgerPage { rows: ledger, total, page, page_size })
}

/// Export up to 10,000 filtered ledger rows as CSV (newest first).
pub async fn export_ledger_csv(
    pool: &SqlitePool,
    filters: &LedgerFilters,
) -> Result<String, sqlx::Error> {
    let page = query_ledger(pool, filters, 1, 10_000).await?;
    let mut out = String::from(
        "id,timestamp_utc,profile_slug,app_id,provider_id,key_id,billing_tag,remote_model_id,\
         prompt_tokens,completion_tokens,computed_cost_usd,estimated_saved_usd,latency_ms,\
         http_status,failover_triggered\n",
    );
    for r in &page.rows {
        let cols = vec![
            r.id.to_string(),
            csv_escape(&r.timestamp_utc),
            csv_escape(&r.profile_slug),
            csv_escape(r.app_id.as_deref().unwrap_or("")),
            csv_escape(&r.provider_id),
            csv_escape(&r.key_id),
            csv_escape(&r.billing_tag),
            csv_escape(&r.remote_model_id),
            r.prompt_tokens.to_string(),
            r.completion_tokens.to_string(),
            format!("{:.6}", r.computed_cost_usd),
            format!("{:.6}", r.estimated_saved_usd),
            r.latency_ms.to_string(),
            r.http_status.to_string(),
            if r.failover_triggered { "1".into() } else { "0".into() },
        ];
        out.push_str(&cols.join(","));
        out.push('\n');
    }
    Ok(out)
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

// ---------------------------------------------------------------------------
// Model aliases (alias -> routing list slug)
// ---------------------------------------------------------------------------

pub async fn upsert_model_alias(
    pool: &SqlitePool,
    alias: &str,
    target_slug: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO model_aliases (alias, target_slug) VALUES (?1, ?2)
        ON CONFLICT(alias) DO UPDATE SET target_slug = excluded.target_slug
        "#,
    )
    .bind(alias)
    .bind(target_slug)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_model_alias(pool: &SqlitePool, alias: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM model_aliases WHERE alias = ?1")
        .bind(alias)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn load_model_aliases(pool: &SqlitePool) -> Result<Vec<ModelAlias>, sqlx::Error> {
    let rows = sqlx::query("SELECT alias, target_slug FROM model_aliases ORDER BY alias ASC")
        .fetch_all(pool)
        .await?;
    Ok(rows
        .iter()
        .map(|r| ModelAlias {
            alias: r.try_get("alias").unwrap_or_default(),
            target_slug: r.try_get("target_slug").unwrap_or_default(),
        })
        .collect())
}

/// Persist live quota/spend counters & cooldown status for a key back to SQLite so restarts never reset limits
pub async fn persist_key_usage_counters(
    pool: &SqlitePool,
    key: &ApiKeyConfig,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        UPDATE api_keys SET
            status = ?1,
            cooldown_until_utc = ?2,
            used_requests_today = ?3,
            used_tokens_today = ?4,
            spent_today_usd = ?5,
            spent_month_usd = ?6,
            last_reset_date = ?7,
            last_reset_month = ?8
        WHERE id = ?9
        "#,
    )
    .bind(status_to_str(&key.status))
    .bind(&key.cooldown_until_utc)
    .bind(key.used_requests_today)
    .bind(key.used_tokens_today)
    .bind(key.spent_today_usd)
    .bind(key.spent_month_usd)
    .bind(&key.last_reset_date)
    .bind(&key.last_reset_month)
    .bind(&key.id)
    .execute(pool)
    .await?;

    // Persist live per-model runtime counters/status (source of truth across restarts).
    for (model_id, mq) in &key.model_limits {
        sqlx::query(
            r#"
            INSERT INTO api_key_model_usage (
                key_id, remote_model_id, status, cooldown_until_utc,
                used_requests_today, used_tokens_today, last_reset_date
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(key_id, remote_model_id) DO UPDATE SET
                status = excluded.status,
                cooldown_until_utc = excluded.cooldown_until_utc,
                used_requests_today = excluded.used_requests_today,
                used_tokens_today = excluded.used_tokens_today,
                last_reset_date = excluded.last_reset_date
            "#,
        )
        .bind(&key.id)
        .bind(model_id)
        .bind(status_to_str(&mq.status))
        .bind(&mq.cooldown_until_utc)
        .bind(mq.used_requests_today)
        .bind(mq.used_tokens_today)
        .bind(&mq.last_reset_date)
        .execute(pool)
        .await?;
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct AnalyticsGroupRow {
    pub label: String,
    pub requests: i64,
    pub tokens: i64,
    pub cost_usd: f64,
    pub saved_usd: f64,
    pub failovers: i64,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct UsageAnalyticsSnapshot {
    pub total_requests: i64,
    pub total_tokens: i64,
    pub total_cost_usd: f64,
    pub total_saved_usd: f64,
    pub total_failovers: i64,
    pub by_provider: Vec<AnalyticsGroupRow>,
    pub by_app: Vec<AnalyticsGroupRow>,
    pub by_model: Vec<AnalyticsGroupRow>,
}

/// Query real aggregated usage analytics directly from SQLite usage_ledger
pub async fn query_usage_analytics(pool: &SqlitePool) -> Result<UsageAnalyticsSnapshot, sqlx::Error> {
    let totals = sqlx::query(
        r#"
        SELECT
            COUNT(*) AS reqs,
            COALESCE(SUM(prompt_tokens + completion_tokens), 0) AS toks,
            COALESCE(SUM(computed_cost_usd), 0.0) AS cost,
            COALESCE(SUM(estimated_saved_usd), 0.0) AS saved,
            COALESCE(SUM(failover_triggered), 0) AS failovers
        FROM usage_ledger
        "#,
    )
    .fetch_one(pool)
    .await?;

    let mut snap = UsageAnalyticsSnapshot {
        total_requests: totals.try_get("reqs")?,
        total_tokens: totals.try_get("toks")?,
        total_cost_usd: totals.try_get("cost")?,
        total_saved_usd: totals.try_get("saved")?,
        total_failovers: totals.try_get("failovers")?,
        ..Default::default()
    };

    let prov_rows = sqlx::query(
        r#"
        SELECT
            provider_id AS label,
            COUNT(*) AS reqs,
            COALESCE(SUM(prompt_tokens + completion_tokens), 0) AS toks,
            COALESCE(SUM(computed_cost_usd), 0.0) AS cost,
            COALESCE(SUM(estimated_saved_usd), 0.0) AS saved,
            COALESCE(SUM(failover_triggered), 0) AS failovers
        FROM usage_ledger
        GROUP BY provider_id
        ORDER BY reqs DESC
        "#,
    )
    .fetch_all(pool)
    .await?;
    for r in prov_rows {
        snap.by_provider.push(AnalyticsGroupRow {
            label: r.try_get("label")?,
            requests: r.try_get("reqs")?,
            tokens: r.try_get("toks")?,
            cost_usd: r.try_get("cost")?,
            saved_usd: r.try_get("saved")?,
            failovers: r.try_get("failovers")?,
        });
    }

    let app_rows = sqlx::query(
        r#"
        SELECT
            COALESCE(NULLIF(app_id, ''), 'direct-client') AS label,
            COUNT(*) AS reqs,
            COALESCE(SUM(prompt_tokens + completion_tokens), 0) AS toks,
            COALESCE(SUM(computed_cost_usd), 0.0) AS cost,
            COALESCE(SUM(estimated_saved_usd), 0.0) AS saved,
            COALESCE(SUM(failover_triggered), 0) AS failovers
        FROM usage_ledger
        GROUP BY COALESCE(NULLIF(app_id, ''), 'direct-client')
        ORDER BY reqs DESC
        "#,
    )
    .fetch_all(pool)
    .await?;
    for r in app_rows {
        snap.by_app.push(AnalyticsGroupRow {
            label: r.try_get("label")?,
            requests: r.try_get("reqs")?,
            tokens: r.try_get("toks")?,
            cost_usd: r.try_get("cost")?,
            saved_usd: r.try_get("saved")?,
            failovers: r.try_get("failovers")?,
        });
    }

    let model_rows = sqlx::query(
        r#"
        SELECT
            remote_model_id AS label,
            COUNT(*) AS reqs,
            COALESCE(SUM(prompt_tokens + completion_tokens), 0) AS toks,
            COALESCE(SUM(computed_cost_usd), 0.0) AS cost,
            COALESCE(SUM(estimated_saved_usd), 0.0) AS saved,
            COALESCE(SUM(failover_triggered), 0) AS failovers
        FROM usage_ledger
        GROUP BY remote_model_id
        ORDER BY reqs DESC
        LIMIT 25
        "#,
    )
    .fetch_all(pool)
    .await?;
    for r in model_rows {
        snap.by_model.push(AnalyticsGroupRow {
            label: r.try_get("label")?,
            requests: r.try_get("reqs")?,
            tokens: r.try_get("toks")?,
            cost_usd: r.try_get("cost")?,
            saved_usd: r.try_get("saved")?,
            failovers: r.try_get("failovers")?,
        });
    }

    Ok(snap)
}

/// Serialize full configuration backup to JSON string (matching frontend Export/Import)
pub fn serialize_backup_json(
    payload: &BackupPayloadV3,
    mask_secrets: bool,
) -> Result<String, serde_json::Error> {
    let mut out = payload.clone();
    if mask_secrets {
        for k in &mut out.keys {
            k.secret_masked = "***MASKED***".to_string();
        }
    }
    serde_json::to_string_pretty(&out)
}

/// Auto-prune logs keeping the latest 10,000 rows to prevent SQLite bloat
pub async fn prune_old_logs(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM usage_ledger WHERE id NOT IN (SELECT id FROM usage_ledger ORDER BY id DESC LIMIT 10000)",
    )
    .execute(pool)
    .await?;
    sqlx::query("PRAGMA optimize").execute(pool).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    async fn setup_temp_db() -> (SqlitePool, PathBuf) {
        let db_path = std::env::temp_dir().join(format!(
            "local_ai_router_test_{}.db",
            uuid::Uuid::new_v4()
        ));
        let pool = init_db(&db_path).await.expect("init_db should succeed");
        (pool, db_path)
    }

    fn cleanup_temp_db(db_path: &Path) {
        let _ = std::fs::remove_file(db_path);
        let _ = std::fs::remove_file(format!("{}-wal", db_path.display()));
        let _ = std::fs::remove_file(format!("{}-shm", db_path.display()));
    }

    fn sample_provider() -> ProviderDef {
        ProviderDef {
            id: "p-groq-test".into(),
            name: "Groq Test".into(),
            category: "llm".into(),
            billing_mode: BillingTag::Free,
            req_type: RequirementType::NoCard,
            req_details: "No card required".into(),
            safe_procedure: "Use free tier".into(),
            traps: vec!["RPM cap".into()],
            multi_key_policy: MultiKeyPolicy::Allowed,
            multi_key_note: "Allowed".into(),
            base_url: "https://api.groq.com/openai/v1".into(),
            reset_timezone: "UTC".into(),
            trains_on_free_data: false,
            is_enabled: true,
            protocol: "openai".into(),
        }
    }

    fn sample_free_key(id: &str, provider_id: &str) -> ApiKeyConfig {
        ApiKeyConfig {
            id: id.into(),
            provider_id: provider_id.into(),
            key_name: "Groq Free #1".into(),
            billing_tag: BillingTag::Free,
            keychain_ref: format!("ref-{id}"),
            model_limits: HashMap::new(),
            secret_masked: "gsk_...9999".into(),
            zero_charge_guard: false, // Must be auto-enforced to true
            zero_charge_hard_stop_pct: 0.95,
            rpm_limit: Some(30),
            rpd_limit: Some(14400),
            tpm_limit: Some(6000),
            tpd_limit: Some(500000),
            monthly_budget_usd: 99.0, // Must be auto-enforced to 0.0
            daily_budget_usd: 10.0,   // Must be auto-enforced to 0.0
            input_price_per_1m_usd: 1.0,
            output_price_per_1m_usd: 2.0,
            cap_action: CapAction::WarnOnly, // Must be auto-enforced to StopAndFailover
            status: BucketStatus::Healthy,
            cooldown_until_utc: None,
            used_requests_today: 12,
            used_tokens_today: 4200,
            spent_today_usd: 0.0,
            spent_month_usd: 0.0,
            last_reset_date: Some("2026-12-25".into()),
            last_reset_month: Some("2026-12".into()),
            is_enabled: true,
        }
    }

    #[tokio::test]
    async fn sqlite_crud_roundtrip_providers_keys_and_profiles() {
        let (pool, db_path) = setup_temp_db().await;

        let prov = sample_provider();
        upsert_provider(&pool, &prov).await.expect("upsert_provider");

        let key = sample_free_key("k-1", &prov.id);
        upsert_api_key(&pool, &key).await.expect("upsert_api_key");

        let profile = RoutingProfile {
            id: "prof-1".into(),
            slug: "free-daily".into(),
            title: "قائمة اليوم المجانية".into(),
            filter_tags: vec!["fast".into(), "arabic".into()],
            min_context_window: 32000,
            enforce_filter_mode: "soft".into(),
            no_consecutive_prov: false,
            strict_unique_prov: false,
            no_training_only: true,
            ttft_timeout_ms: 8000,
            ordered_model_ids: vec![],
            ordered_key_items: vec![ProfileKeyItem {
                id: "item-1".into(),
                provider_id: prov.id.clone(),
                key_id: key.id.clone(),
                remote_model_id: "llama-3.3-70b-versatile".into(),
                display_name: "Llama 3.3 70B".into(),
                capabilities: ModelCapabilities::default(),
                context_window: 128000,
                is_enabled: true,
            }],
        };
        upsert_routing_profile(&pool, &profile)
            .await
            .expect("upsert_routing_profile");

        let (providers, keys, profiles) = load_full_state(&pool).await.expect("load_full_state");
        assert_eq!(providers.len(), 1);
        assert_eq!(providers[0].id, "p-groq-test");
        assert_eq!(keys.len(), 1);
        assert!(keys[0].zero_charge_guard);
        assert_eq!(keys[0].monthly_budget_usd, 0.0);
        assert_eq!(keys[0].cap_action, CapAction::StopAndFailover);
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].ordered_key_items.len(), 1);
        assert_eq!(profiles[0].ordered_key_items[0].remote_model_id, "llama-3.3-70b-versatile");

        delete_routing_profile(&pool, &profile.id).await.expect("delete_routing_profile");
        delete_api_key(&pool, &key.id).await.expect("delete_api_key");
        delete_provider(&pool, &prov.id).await.expect("delete_provider");

        let (p2, k2, pr2) = load_full_state(&pool).await.expect("load_full_state after delete");
        assert!(p2.is_empty());
        assert!(k2.is_empty());
        assert!(pr2.is_empty());

        pool.close().await;
        cleanup_temp_db(&db_path);
    }

    #[tokio::test]
    async fn sqlite_check_constraint_blocks_unprotected_free_key() {
        let (pool, db_path) = setup_temp_db().await;
        let prov = sample_provider();
        upsert_provider(&pool, &prov).await.expect("upsert_provider");

        // Attempt to bypass Rust invariants with raw SQL setting zero_charge_guard = 0 on a free key
        let raw_insert = sqlx::query(
            r#"
            INSERT INTO api_keys (
                id, provider_id, key_name, billing_tag, keychain_ref,
                zero_charge_guard, cap_action
            ) VALUES ('k-bad', 'p-groq-test', 'Unsafe Free', 'free', 'ref-bad', 0, 'warn_only')
            "#,
        )
        .execute(&pool)
        .await;

        assert!(
            raw_insert.is_err(),
            "SQLite CHECK constraint must reject free keys with zero_charge_guard = 0"
        );

        pool.close().await;
        cleanup_temp_db(&db_path);
    }

    #[tokio::test]
    async fn sqlite_usage_ledger_and_prune() {
        let (pool, db_path) = setup_temp_db().await;
        // usage_ledger enforces FKs to providers/api_keys/connected_apps:
        // create the referenced rows before inserting a ledger record.
        upsert_provider(&pool, &sample_provider()).await.expect("upsert_provider");
        let key = sample_free_key("k-1", "p-groq-test");
        upsert_api_key(&pool, &key).await.expect("upsert_api_key");
        sqlx::query("INSERT INTO connected_apps (id, app_name) VALUES ('cursor', 'Cursor')")
            .execute(&pool)
            .await
            .expect("insert connected_app");
        let rec = UsageRecord {
            profile_slug: "free-daily".into(),
            app_id: Some("cursor".into()),
            provider_id: "p-groq-test".into(),
            key_id: "k-1".into(),
            billing_tag: BillingTag::Free,
            remote_model_id: "llama-3.3-70b-versatile".into(),
            prompt_tokens: 500,
            completion_tokens: 250,
            computed_cost_usd: 0.0,
            estimated_saved_usd: 0.001125,
            latency_ms: 420,
            http_status: 200,
            failover_triggered: false,
        };
        record_usage_ledger(&pool, &rec).await.expect("record_usage_ledger");
        prune_old_logs(&pool).await.expect("prune_old_logs");

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM usage_ledger")
            .fetch_one(&pool)
            .await
            .expect("count usage_ledger");
        assert_eq!(count, 1);

        pool.close().await;
        cleanup_temp_db(&db_path);
    }

    #[tokio::test]
    async fn model_aliases_upsert_load_delete() {
        let (pool, db_path) = setup_temp_db().await;
        upsert_model_alias(&pool, "gpt-4o", "coding").await.expect("upsert alias");
        upsert_model_alias(&pool, "fast", "general").await.expect("upsert alias 2");
        // Upserting the same alias retargets it.
        upsert_model_alias(&pool, "fast", "coding").await.expect("retarget alias");

        let loaded = load_model_aliases(&pool).await.expect("load aliases");
        assert_eq!(loaded.len(), 2);
        let map: HashMap<String, String> = loaded
            .into_iter()
            .map(|a| (a.alias, a.target_slug))
            .collect();
        assert_eq!(map.get("gpt-4o").map(String::as_str), Some("coding"));
        assert_eq!(map.get("fast").map(String::as_str), Some("coding"), "retarget must persist");

        delete_model_alias(&pool, "gpt-4o").await.expect("delete alias");
        let after = load_model_aliases(&pool).await.expect("reload aliases");
        assert_eq!(after.len(), 1);
        assert_eq!(after[0].alias, "fast");

        pool.close().await;
        cleanup_temp_db(&db_path);
    }

    #[tokio::test]
    async fn query_ledger_filters_paginate_and_export_csv() {
        let (pool, db_path) = setup_temp_db().await;
        let prov = sample_provider();
        upsert_provider(&pool, &prov).await.expect("upsert_provider");
        upsert_api_key(&pool, &sample_free_key("k-led", &prov.id))
            .await
            .expect("upsert_api_key");
        sqlx::query("INSERT INTO connected_apps (id, app_name) VALUES ('app-x', 'App X')")
            .execute(&pool)
            .await
            .expect("insert connected_app");

        let mk = |n: i64, status: u16, model: &str| UsageRecord {
            profile_slug: "p".into(),
            app_id: Some("app-x".into()),
            provider_id: prov.id.clone(),
            key_id: "k-led".into(),
            billing_tag: BillingTag::Free,
            remote_model_id: model.into(),
            prompt_tokens: 10 * n,
            completion_tokens: 5,
            computed_cost_usd: 0.0,
            estimated_saved_usd: 0.0,
            latency_ms: n,
            http_status: status,
            failover_triggered: status >= 400,
        };
        for i in 1..=12 {
            let rec = if i % 4 == 0 {
                mk(i, 429, "llama-3.3-70b")
            } else {
                mk(i, 200, "llama-3.3-70b")
            };
            record_usage_ledger(&pool, &rec).await.expect("record");
        }

        // No filters: total 12, first page of 5, newest first.
        let page = query_ledger(&pool, &LedgerFilters::default(), 1, 5)
            .await
            .expect("query_ledger");
        assert_eq!(page.total, 12);
        assert_eq!(page.rows.len(), 5);
        assert_eq!(page.rows[0].prompt_tokens, 120);

        // Second page.
        let page2 = query_ledger(&pool, &LedgerFilters::default(), 2, 5)
            .await
            .expect("query_ledger p2");
        assert_eq!(page2.rows.len(), 5);
        assert_eq!(page2.rows[0].prompt_tokens, 70);

        // errors_only filter.
        let errs = query_ledger(
            &pool,
            &LedgerFilters { errors_only: Some(true), ..Default::default() },
            1,
            50,
        )
        .await
        .expect("query_ledger errors");
        assert_eq!(errs.total, 3);
        assert!(errs.rows.iter().all(|r| r.http_status >= 400));

        // Model LIKE filter.
        let m = query_ledger(
            &pool,
            &LedgerFilters {
                remote_model_id: Some("70b".into()),
                ..Default::default()
            },
            1,
            50,
        )
        .await
        .expect("query_ledger model");
        assert_eq!(m.total, 12);

        // CSV export: header + 12 rows, commas escaped.
        let csv = export_ledger_csv(&pool, &LedgerFilters::default())
            .await
            .expect("export csv");
        assert!(csv.starts_with("id,timestamp_utc"));
        assert_eq!(csv.lines().count(), 13);

        pool.close().await;
        cleanup_temp_db(&db_path);
    }

    #[tokio::test]
    async fn sqlite_allows_duplicate_same_model_items_in_one_profile() {
        let (pool, db_path) = setup_temp_db().await;
        let prov = sample_provider();
        upsert_provider(&pool, &prov).await.unwrap();
        let key = sample_free_key("k-dup", &prov.id);
        upsert_api_key(&pool, &key).await.unwrap();

        let dup_item = |id: &str| ProfileKeyItem {
            id: id.into(),
            provider_id: prov.id.clone(),
            key_id: key.id.clone(),
            remote_model_id: "gpt-oss-120b".into(),
            display_name: "GPT-OSS 120B".into(),
            capabilities: ModelCapabilities::default(),
            context_window: 128000,
            is_enabled: true,
        };
        let profile = RoutingProfile {
            id: "prof-dup".into(),
            slug: "dupes".into(),
            title: "تكرار نفس النموذج".into(),
            filter_tags: vec![],
            min_context_window: 0,
            enforce_filter_mode: "off".into(),
            no_consecutive_prov: false,
            strict_unique_prov: false,
            no_training_only: false,
            ttft_timeout_ms: 8000,
            ordered_model_ids: vec![],
            ordered_key_items: vec![dup_item("item-a"), dup_item("item-b"), dup_item("item-c")],
        };
        upsert_routing_profile(&pool, &profile).await.expect("upsert_routing_profile");

        let (_p, _k, profiles) = load_full_state(&pool).await.expect("load_full_state");
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].ordered_key_items.len(), 3, "duplicate (provider, key, model) items must all persist");
        assert!(profiles[0].ordered_key_items.iter().all(|i| i.remote_model_id == "gpt-oss-120b"));

        pool.close().await;
        cleanup_temp_db(&db_path);
    }

    #[tokio::test]
    async fn sqlite_persists_per_model_limits_and_usage_across_reload() {
        let (pool, db_path) = setup_temp_db().await;
        let prov = sample_provider();
        upsert_provider(&pool, &prov).await.unwrap();
        let mut key = sample_free_key("k-ml", &prov.id);
        key.model_limits.insert(
            "gemini-3.8-flash".into(),
            crate::models::ModelQuota {
                rpd_limit: Some(200),
                tpd_limit: Some(1_000_000),
                ..crate::models::ModelQuota::default()
            },
        );
        upsert_api_key(&pool, &key).await.unwrap();

        // Simulate live per-model usage + a model-specific cooldown.
        {
            let mut live = key.clone();
            live.model_limits.get_mut("gemini-3.8-flash").unwrap().used_requests_today = 137;
            live.model_limits.get_mut("gemini-3.8-flash").unwrap().status = BucketStatus::HardExhausted;
            persist_key_usage_counters(&pool, &live).await.unwrap();
        }

        let (_p, loaded, _pr) = load_full_state(&pool).await.unwrap();
        let mq = loaded[0].model_limits.get("gemini-3.8-flash").expect("model limits survive reload");
        assert_eq!(mq.rpd_limit, Some(200));
        assert_eq!(mq.used_requests_today, 137, "per-model counters survive reload");
        assert_eq!(mq.status, BucketStatus::HardExhausted, "per-model cooldown survives reload");

        pool.close().await;
        cleanup_temp_db(&db_path);
    }

    #[test]
    fn backup_json_masks_secrets_when_requested() {
        let payload = BackupPayloadV3 {
            app: "local-ai-quota-router".into(),
            version: 3,
            exported_at: "2026-12-25T08:00:00Z".into(),
            providers: vec![sample_provider()],
            keys: vec![sample_free_key("k-1", "p-groq-test")],
            lists: vec![],
        };
        let masked = serialize_backup_json(&payload, true).expect("serialize masked");
        assert!(masked.contains("***MASKED***"));
        assert!(!masked.contains("gsk_...9999"));

        let unmasked = serialize_backup_json(&payload, false).expect("serialize unmasked");
        assert!(unmasked.contains("gsk_...9999"));
    }

    #[tokio::test]
    async fn sqlite_persist_key_usage_counters_and_analytics_survive_reload() {
        let (pool, db_path) = setup_temp_db().await;
        let prov = sample_provider();
        upsert_provider(&pool, &prov).await.unwrap();
        let mut key = sample_free_key("k-persist", &prov.id);
        upsert_api_key(&pool, &key).await.unwrap();

        key.used_requests_today = 88;
        key.used_tokens_today = 123456;
        key.status = BucketStatus::SoftCooldown;
        persist_key_usage_counters(&pool, &key).await.unwrap();

        let (_p, loaded_keys, _pr) = load_full_state(&pool).await.unwrap();
        assert_eq!(loaded_keys[0].used_requests_today, 88);
        assert_eq!(loaded_keys[0].used_tokens_today, 123456);
        assert_eq!(loaded_keys[0].status, BucketStatus::SoftCooldown);

        // usage_ledger.app_id references connected_apps: create the app row first.
        sqlx::query("INSERT INTO connected_apps (id, app_name) VALUES ('cursor', 'Cursor')")
            .execute(&pool)
            .await
            .expect("insert connected_app");

        let rec = UsageRecord {
            profile_slug: "free-daily".into(),
            app_id: Some("cursor".into()),
            provider_id: prov.id.clone(),
            key_id: key.id.clone(),
            billing_tag: BillingTag::Free,
            remote_model_id: "llama-3.3-70b-versatile".into(),
            prompt_tokens: 1000,
            completion_tokens: 500,
            computed_cost_usd: 0.0,
            estimated_saved_usd: 0.00225,
            latency_ms: 310,
            http_status: 200,
            failover_triggered: true,
        };
        record_usage_ledger(&pool, &rec).await.unwrap();
        let analytics = query_usage_analytics(&pool).await.unwrap();
        assert_eq!(analytics.total_requests, 1);
        assert_eq!(analytics.total_tokens, 1500);
        assert_eq!(analytics.total_failovers, 1);
        assert_eq!(analytics.by_app[0].label, "cursor");

        pool.close().await;
        cleanup_temp_db(&db_path);
    }
}
