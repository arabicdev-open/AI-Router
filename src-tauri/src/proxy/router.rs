use crate::models::{
    ApiKeyConfig, BillingTag, BucketStatus, CapAction, ModelEntry, ProfileKeyItem,
    ProviderAccount, ProviderDef, QuotaBucket, RequirementType, RoutingProfile, UsageRecord,
};
use chrono::{DateTime, Duration, Utc};
use chrono_tz::Tz;
use std::collections::HashMap;
use std::str::FromStr;

/// In-flight reservation for a key: what a selected-but-not-yet-completed request
/// has already claimed from the daily/RPD/TPD/budget quotas. Reservations are made
/// atomically with the guard check (select_keyed_candidates) and settled when the
/// request completes (record_usage_and_cost) or fails (release_key_reservation),
/// so concurrent requests cannot slip past the quota guard (CWE-362).
#[derive(Debug, Default, Clone)]
pub struct KeyReservation {
    pub requests: i64,
    pub tokens: i64,
    pub cost_usd: f64,
}

#[derive(Debug, Default)]
pub struct RouterState {
    // V2 Multi-Key & Billing State
    pub providers: HashMap<String, ProviderDef>,
    pub api_keys: HashMap<String, ApiKeyConfig>,
    // Legacy Stage 1 maps preserved for compatibility
    pub accounts: HashMap<String, ProviderAccount>,
    pub buckets: HashMap<String, QuotaBucket>,
    pub models: HashMap<String, ModelEntry>,
    pub profiles_by_slug: HashMap<String, RoutingProfile>,
    /// Model aliases (alias -> target profile slug) resolved before routing.
    pub model_aliases: HashMap<String, String>,
    /// Rolling 60-second request/token history per key_id for RPM & TPM enforcement
    pub rpm_window: HashMap<String, Vec<(DateTime<Utc>, i64)>>,
    /// Outstanding in-flight quota reservations per key_id
    pub reservations: HashMap<String, KeyReservation>,
    /// Per-(key_id, remote_model_id) in-flight reservations for per-model quotas
    pub model_reservations: HashMap<(String, String), KeyReservation>,
    /// Per-(key_id, remote_model_id) rolling 60s window for model-level RPM/TPM
    pub model_rpm_window: HashMap<(String, String), Vec<(DateTime<Utc>, i64)>>,
}

#[derive(Debug, Default)]
pub struct IncomingRequirements {
    pub needs_vision: bool,
    pub needs_tools: bool,
    pub estimated_tokens: i64,
    pub max_output_tokens: i64,
    /// Embeddings produce no completion tokens: their output projection floors at 0
    /// instead of the conservative 512-token chat default.
    pub is_embedding: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyGuardDecision {
    Allow,
    AllowWithWarning(String),
    BlockAndFailover(String),
}

/// Per-model guard context: which model is being requested on the key plus its
/// own rolling-window and in-flight reservation snapshots.
#[derive(Debug, Clone)]
pub struct ModelGuardContext<'a> {
    pub remote_model_id: &'a str,
    pub recent_rpm: i64,
    pub recent_tpm: i64,
    pub reserved: KeyReservation,
}

impl RouterState {
    /// Estimate multilingual (Arabic + Latin + image) prompt tokens conservatively with 15% safety margin
    pub fn estimate_prompt_tokens(text: &str, image_count: usize) -> i64 {
        let mut non_ascii = 0usize;
        let mut ascii = 0usize;
        for ch in text.chars() {
            if ch.is_ascii() {
                ascii += 1;
            } else {
                non_ascii += 1;
            }
        }
        let base = (non_ascii as f64 / 2.2) + (ascii as f64 / 3.8) + (image_count as f64 * 1200.0);
        (base * 1.15).ceil() as i64
    }

    /// Lazy Daily & Monthly Reset Check for an ApiKeyConfig in its provider's timezone
    pub fn refresh_key_status(&mut self, key_id: &str, now_utc: DateTime<Utc>) {
        let Some(key) = self.api_keys.get_mut(key_id) else {
            return;
        };
        key.enforce_invariants();

        let tz_name = self
            .providers
            .get(&key.provider_id)
            .map(|p| p.reset_timezone.as_str())
            .unwrap_or("UTC");
        let tz = Tz::from_str(tz_name).unwrap_or(chrono_tz::UTC);
        let local_now = now_utc.with_timezone(&tz);
        let today_local = local_now.format("%Y-%m-%d").to_string();
        let month_local = local_now.format("%Y-%m").to_string();

        if key.last_reset_date.as_deref() != Some(&today_local) {
            key.used_requests_today = 0;
            key.used_tokens_today = 0;
            key.spent_today_usd = 0.0;
            key.last_reset_date = Some(today_local.clone());
            if matches!(key.status, BucketStatus::HardExhausted | BucketStatus::BudgetCapped) {
                key.status = BucketStatus::Healthy;
                key.cooldown_until_utc = None;
            }
        }

        if key.last_reset_month.as_deref() != Some(&month_local) {
            key.spent_month_usd = 0.0;
            key.last_reset_month = Some(month_local);
            if key.status == BucketStatus::BudgetCapped {
                key.status = BucketStatus::Healthy;
            }
        }

        if matches!(key.status, BucketStatus::SoftCooldown | BucketStatus::HardExhausted) {
            if let Some(ref until_str) = key.cooldown_until_utc {
                if let Ok(until_dt) = DateTime::parse_from_rfc3339(until_str) {
                    if now_utc >= until_dt.with_timezone(&Utc) {
                        key.status = BucketStatus::Healthy;
                        key.cooldown_until_utc = None;
                    }
                }
            }
        }

        // Per-model daily reset + cooldown expiry (each model on this key has its
        // own quota window, e.g. per-model Gemini daily quotas).
        for (_mid, mq) in key.model_limits.iter_mut() {
            if mq.last_reset_date.as_deref() != Some(&today_local) {
                mq.used_requests_today = 0;
                mq.used_tokens_today = 0;
                mq.last_reset_date = Some(today_local.clone());
                if matches!(mq.status, BucketStatus::HardExhausted | BucketStatus::BudgetCapped) {
                    mq.status = BucketStatus::Healthy;
                    mq.cooldown_until_utc = None;
                }
            }
            if matches!(mq.status, BucketStatus::SoftCooldown | BucketStatus::HardExhausted) {
                if let Some(ref until_str) = mq.cooldown_until_utc {
                    if let Ok(until_dt) = DateTime::parse_from_rfc3339(until_str) {
                        if now_utc >= until_dt.with_timezone(&Utc) {
                            mq.status = BucketStatus::Healthy;
                            mq.cooldown_until_utc = None;
                        }
                    }
                }
            }
        }
    }

    /// Conservative output-token projection: the client often omits max_tokens, in
    /// which case providers default to large completions, so chat requests floor at
    /// 512 tokens (embeddings at 0 — they produce no completion tokens).
    pub fn projected_output_tokens(req: &IncomingRequirements) -> i64 {
        if req.is_embedding {
            0
        } else {
            req.max_output_tokens.max(512)
        }
    }

    /// Conservative footprint (tokens, USD cost) a request will consume, used both
    /// by the guard projection and the in-flight reservation so both stay in sync.
    pub fn request_projection(key: &ApiKeyConfig, req: &IncomingRequirements) -> (i64, f64) {
        let out_tokens = Self::projected_output_tokens(req);
        let tokens = req.estimated_tokens + out_tokens;
        let cost_usd = if key.billing_tag == BillingTag::Paid {
            (req.estimated_tokens as f64 / 1_000_000.0) * key.input_price_per_1m_usd
                + (out_tokens as f64 / 1_000_000.0) * key.output_price_per_1m_usd
        } else {
            0.0
        };
        (tokens, cost_usd)
    }

    /// Atomically claim a request slot against this key's quotas (call while holding
    /// the same write lock as the guard evaluation).
    pub fn reserve_key(&mut self, key_id: &str, tokens: i64, cost_usd: f64) {
        let res = self.reservations.entry(key_id.to_string()).or_default();
        res.requests += 1;
        res.tokens += tokens;
        res.cost_usd += cost_usd;
        // Also count the request in the rolling RPM/TPM window immediately so a
        // concurrent burst cannot exceed the per-minute limits either.
        let now_ts = Utc::now();
        let cutoff = now_ts - Duration::seconds(60);
        let win = self.rpm_window.entry(key_id.to_string()).or_default();
        win.retain(|(ts, _)| *ts >= cutoff);
        win.push((now_ts, tokens));
    }

    /// Settle/release an in-flight reservation (exact amounts, clamped at zero).
    pub fn release_key_reservation(&mut self, key_id: &str, tokens: i64, cost_usd: f64) {
        if let Some(res) = self.reservations.get_mut(key_id) {
            res.requests = (res.requests - 1).max(0);
            res.tokens = (res.tokens - tokens).max(0);
            res.cost_usd = (res.cost_usd - cost_usd).max(0.0);
        }
    }

    /// Claim a request slot against a specific (key, model) pair's per-model quota.
    pub fn reserve_model(&mut self, key_id: &str, remote_model_id: &str, tokens: i64) {
        let res = self
            .model_reservations
            .entry((key_id.to_string(), remote_model_id.to_string()))
            .or_default();
        res.requests += 1;
        res.tokens += tokens;
        let now_ts = Utc::now();
        let cutoff = now_ts - Duration::seconds(60);
        let win = self
            .model_rpm_window
            .entry((key_id.to_string(), remote_model_id.to_string()))
            .or_default();
        win.retain(|(ts, _)| *ts >= cutoff);
        win.push((now_ts, tokens));
    }

    /// Settle a per-model in-flight reservation.
    pub fn release_model_reservation(&mut self, key_id: &str, remote_model_id: &str, tokens: i64) {
        if let Some(res) = self
            .model_reservations
            .get_mut(&(key_id.to_string(), remote_model_id.to_string()))
        {
            res.requests = (res.requests - 1).max(0);
            res.tokens = (res.tokens - tokens).max(0);
        }
    }

    /// Apply a cooldown to one model under one key (leaves the key and its other
    /// models available). Creates the ModelQuota entry if the model had none.
    pub fn set_model_cooldown(
        &mut self,
        key_id: &str,
        remote_model_id: &str,
        status: BucketStatus,
        cooldown_seconds: Option<i64>,
    ) {
        if let Some(key) = self.api_keys.get_mut(key_id) {
            let mq = key
                .model_limits
                .entry(remote_model_id.to_string())
                .or_default();
            mq.status = status.clone();
            mq.cooldown_until_utc = cooldown_seconds
                .map(|s| (Utc::now() + Duration::seconds(s)).to_rfc3339());
        }
    }

    /// Pre-flight guard enforcing:
    /// 1) Free Keys: Strict $0.00 Zero-Charge Guard (hard-stops before free quota is exceeded,
    ///    using safety margin e.g. 95% on card-required providers so 0 cents are ever charged).
    /// 2) Paid Keys: Custom user daily/monthly USD budgets and TPM/RPD limits.
    /// In-flight reservations (reserved) are folded into every projection so concurrent
    /// requests cannot collectively exceed a limit.
    pub fn evaluate_key_guard(
        key: &ApiKeyConfig,
        provider: &ProviderDef,
        req: &IncomingRequirements,
    ) -> KeyGuardDecision {
        Self::evaluate_key_guard_with_window(
            key,
            provider,
            req,
            0,
            0,
            &KeyReservation::default(),
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn evaluate_key_guard_with_window(
        key: &ApiKeyConfig,
        provider: &ProviderDef,
        req: &IncomingRequirements,
        recent_rpm: i64,
        recent_tpm: i64,
        reserved: &KeyReservation,
        model_ctx: Option<&ModelGuardContext<'_>>,
    ) -> KeyGuardDecision {
        if !key.is_enabled || !provider.is_enabled {
            return KeyGuardDecision::BlockAndFailover("المفتاح أو المزود معطّل".into());
        }
        if key.status != BucketStatus::Healthy {
            return KeyGuardDecision::BlockAndFailover(format!("حالة المفتاح غير متاحة: {:?}", key.status));
        }

        // Strict $0.00 Zero-Charge Guard for Free keys
        if key.billing_tag == BillingTag::Free {
            if !key.zero_charge_guard {
                return KeyGuardDecision::BlockAndFailover(
                    "تم حظر المفتاح المجاني لأن حماية $0.00 غير مفعّلة".into(),
                );
            }
            if key.spent_today_usd > 0.0 || key.spent_month_usd > 0.0 {
                return KeyGuardDecision::BlockAndFailover(
                    "تم إيقاف المفتاح المجاني فوراً لمنع أي خصم مالي ($0.00 Guard)".into(),
                );
            }
        }

        let safety_factor = if key.billing_tag == BillingTag::Free {
            // Card-required free tiers (e.g. Alibaba/Scaleway/Brave/GCP) stop early at hard_stop_pct (default 95%)
            if provider.req_type == RequirementType::CardRequired {
                key.zero_charge_hard_stop_pct.clamp(0.5, 0.98)
            } else {
                1.0
            }
        } else {
            1.0
        };

        if let Some(rpm) = key.rpm_limit {
            let effective_rpm = ((rpm as f64) * safety_factor).floor().max(1.0) as i64;
            if recent_rpm + 1 > effective_rpm {
                return KeyGuardDecision::BlockAndFailover(
                    "بلوغ حد الطلبات في الدقيقة (RPM Guard)".into(),
                );
            }
        }

        if let Some(tpm) = key.tpm_limit {
            let effective_tpm = ((tpm as f64) * safety_factor).floor().max(1.0) as i64;
            let projected_min = recent_tpm + req.estimated_tokens + req.max_output_tokens;
            if projected_min > effective_tpm {
                return KeyGuardDecision::BlockAndFailover(
                    "بلوغ حد التوكنات في الدقيقة (TPM Guard)".into(),
                );
            }
        }

        if let Some(rpd) = key.rpd_limit {
            let effective_rpd = ((rpd as f64) * safety_factor).floor().max(1.0) as i64;
            let projected_req = key.used_requests_today + reserved.requests + 1;
            if projected_req > effective_rpd {
                return KeyGuardDecision::BlockAndFailover(
                    "بلوغ سقف الطلبات اليومي الآمن ($0.00 Guard)".into(),
                );
            }
        }

        if let Some(tpd) = key.tpd_limit {
            let effective_tpd = ((tpd as f64) * safety_factor).floor().max(1.0) as i64;
            let projected = key.used_tokens_today
                + reserved.tokens
                + req.estimated_tokens
                + Self::projected_output_tokens(req);
            if projected > effective_tpd {
                return KeyGuardDecision::BlockAndFailover(
                    "بلوغ سقف التوكنات اليومي الآمن ($0.00 Guard)".into(),
                );
            }
        }

        if key.billing_tag == BillingTag::Paid {
            let est_in_cost = (req.estimated_tokens as f64 / 1_000_000.0) * key.input_price_per_1m_usd;
            let est_out_cost =
                (Self::projected_output_tokens(req) as f64 / 1_000_000.0) * key.output_price_per_1m_usd;
            let est_total = est_in_cost + est_out_cost;

            let daily_breach = key.daily_budget_usd > 0.0
                && (key.spent_today_usd + reserved.cost_usd + est_total) > key.daily_budget_usd;
            let monthly_breach = key.monthly_budget_usd > 0.0
                && (key.spent_month_usd + reserved.cost_usd + est_total) > key.monthly_budget_usd;

            if daily_breach || monthly_breach {
                let reason = if monthly_breach {
                    "تجاوز السقف الشهري للمفتاح المدفوع".to_string()
                } else {
                    "تجاوز السقف اليومي للمفتاح المدفوع".to_string()
                };
                return match key.cap_action {
                    CapAction::StopAndFailover => KeyGuardDecision::BlockAndFailover(reason),
                    CapAction::WarnOnly => KeyGuardDecision::AllowWithWarning(reason),
                };
            }
        }

        // Per-model quota overrides (e.g. Google grants each Gemini model its own
        // daily quota on the same key). Only applied when the user defined limits
        // for this specific model on this key.
        if let Some(ctx) = model_ctx {
            if let Some(mq) = key.model_limits.get(ctx.remote_model_id) {
                if !matches!(mq.status, BucketStatus::Healthy) {
                    return KeyGuardDecision::BlockAndFailover(format!(
                        "حدود النموذج '{}' غير متاحة حالياً ({:?})",
                        ctx.remote_model_id, mq.status
                    ));
                }
                let model_safety = safety_factor;
                if let Some(rpm) = mq.rpm_limit {
                    let effective = ((rpm as f64) * model_safety).floor().max(1.0) as i64;
                    if ctx.recent_rpm + 1 > effective {
                        return KeyGuardDecision::BlockAndFailover(format!(
                            "بلوغ حد الطلبات/الدقيقة الخاص بالنموذج '{}'",
                            ctx.remote_model_id
                        ));
                    }
                }
                if let Some(tpm) = mq.tpm_limit {
                    let effective = ((tpm as f64) * model_safety).floor().max(1.0) as i64;
                    let projected_min = ctx.recent_tpm + req.estimated_tokens
                        + Self::projected_output_tokens(req);
                    if projected_min > effective {
                        return KeyGuardDecision::BlockAndFailover(format!(
                            "بلوغ حد التوكنات/الدقيقة الخاص بالنموذج '{}'",
                            ctx.remote_model_id
                        ));
                    }
                }
                if let Some(rpd) = mq.rpd_limit {
                    let effective = ((rpd as f64) * model_safety).floor().max(1.0) as i64;
                    if mq.used_requests_today + ctx.reserved.requests + 1 > effective {
                        return KeyGuardDecision::BlockAndFailover(format!(
                            "بلوغ السقف اليومي الآمن للنموذج '{}' ($0.00 Guard)",
                            ctx.remote_model_id
                        ));
                    }
                }
                if let Some(tpd) = mq.tpd_limit {
                    let effective = ((tpd as f64) * model_safety).floor().max(1.0) as i64;
                    let projected = mq.used_tokens_today + ctx.reserved.tokens
                        + req.estimated_tokens
                        + Self::projected_output_tokens(req);
                    if projected > effective {
                        return KeyGuardDecision::BlockAndFailover(format!(
                            "بلوغ سقف التوكنات اليومي الآمن للنموذج '{}' ($0.00 Guard)",
                            ctx.remote_model_id
                        ));
                    }
                }
            }
        }

        KeyGuardDecision::Allow
    }

    /// V2 Multi-Key Candidate Selector:
    /// Supports repeating the same model 10+ times across different keys or providers in one list!
    pub fn select_keyed_candidates(
        &mut self,
        profile_slug: &str,
        req: &IncomingRequirements,
    ) -> Vec<(ProfileKeyItem, ApiKeyConfig, ProviderDef)> {
        let now = Utc::now();
        let Some(profile) = self.profiles_by_slug.get(profile_slug).cloned() else {
            return vec![];
        };

        let mut results = Vec::new();
        let mut last_provider_id: Option<String> = None;
        let mut seen_providers: std::collections::HashSet<String> = std::collections::HashSet::new();

        for item in &profile.ordered_key_items {
            if !item.is_enabled {
                continue;
            }
            if profile.no_consecutive_prov && last_provider_id.as_deref() == Some(&item.provider_id) {
                continue;
            }
            if profile.strict_unique_prov && seen_providers.contains(&item.provider_id) {
                continue;
            }
            self.refresh_key_status(&item.key_id, now);

            let (Some(key), Some(provider)) = (
                self.api_keys.get(&item.key_id).cloned(),
                self.providers.get(&item.provider_id).cloned(),
            ) else {
                continue;
            };

            if profile.no_training_only && provider.trains_on_free_data && key.billing_tag == BillingTag::Free {
                continue;
            }
            if req.needs_vision && !item.capabilities.vision {
                continue;
            }
            if req.needs_tools && !item.capabilities.tools {
                continue;
            }
            if req.estimated_tokens > 0 && item.context_window > 0 && req.estimated_tokens > item.context_window {
                continue;
            }

            let cutoff = now - Duration::seconds(60);
            let (recent_rpm, recent_tpm) = if let Some(win) = self.rpm_window.get_mut(&key.id) {
                win.retain(|(ts, _)| *ts >= cutoff);
                let reqs = win.len() as i64;
                let toks: i64 = win.iter().map(|(_, t)| *t).sum();
                (reqs, toks)
            } else {
                (0, 0)
            };

            let reserved_snapshot = self
                .reservations
                .get(&item.key_id)
                .cloned()
                .unwrap_or_default();

            // Per-model reservation + rolling window snapshots for the guard.
            let pair = (item.key_id.clone(), item.remote_model_id.clone());
            let model_reserved = self
                .model_reservations
                .get(&pair)
                .cloned()
                .unwrap_or_default();
            let (model_rpm, model_tpm) = if let Some(win) = self.model_rpm_window.get_mut(&pair) {
                win.retain(|(ts, _)| *ts >= cutoff);
                (win.len() as i64, win.iter().map(|(_, t)| *t).sum())
            } else {
                (0, 0)
            };
            let model_ctx = ModelGuardContext {
                remote_model_id: &item.remote_model_id,
                recent_rpm: model_rpm,
                recent_tpm: model_tpm,
                reserved: model_reserved,
            };

            match Self::evaluate_key_guard_with_window(
                &key,
                &provider,
                req,
                recent_rpm,
                recent_tpm,
                &reserved_snapshot,
                Some(&model_ctx),
            ) {
                KeyGuardDecision::Allow | KeyGuardDecision::AllowWithWarning(_) => {
                    // Atomically (same write lock as the guard) reserve this request's
                    // footprint so concurrent requests see it in every projection.
                    let (res_tokens, res_cost) = Self::request_projection(&key, req);
                    self.reserve_key(&item.key_id, res_tokens, res_cost);
                    self.reserve_model(&item.key_id, &item.remote_model_id, res_tokens);
                    last_provider_id = Some(item.provider_id.clone());
                    seen_providers.insert(item.provider_id.clone());
                    results.push((item.clone(), key, provider));
                }
                KeyGuardDecision::BlockAndFailover(_) => continue,
            }
        }

        results
    }

    /// Record completed request usage, computing $0.00 for Free keys and exact USD cost for Paid keys.
    /// `res_tokens`/`res_cost_usd` must be the reservation amounts claimed at selection time
    /// (RouterState::request_projection) so the in-flight reservation settles exactly.
    #[allow(clippy::too_many_arguments)]
    pub fn record_usage_and_cost(
        &mut self,
        profile_slug: &str,
        app_id: Option<String>,
        key_id: &str,
        remote_model_id: &str,
        prompt_tokens: i64,
        completion_tokens: i64,
        latency_ms: i64,
        http_status: u16,
        failover_triggered: bool,
        res_tokens: i64,
        res_cost_usd: f64,
    ) -> Option<UsageRecord> {
        let key = self.api_keys.get_mut(key_id)?;
        key.enforce_invariants();

        key.used_requests_today += 1;
        key.used_tokens_today += prompt_tokens + completion_tokens;
        // Per-model counters (only tracked when the user defined per-model limits
        // for this model, or a model-specific cooldown entry exists).
        if let Some(mq) = key.model_limits.get_mut(remote_model_id) {
            mq.used_requests_today += 1;
            mq.used_tokens_today += prompt_tokens + completion_tokens;
        }

        let (computed_cost_usd, estimated_saved_usd) = if key.billing_tag == BillingTag::Free {
            // Reference blended market rate (~$1.50 / 1M tokens) to estimate user savings on Free tier
            let saved = ((prompt_tokens + completion_tokens) as f64 / 1_000_000.0) * 1.50;
            (0.0, saved)
        } else {
            let cost = (prompt_tokens as f64 / 1_000_000.0) * key.input_price_per_1m_usd
                + (completion_tokens as f64 / 1_000_000.0) * key.output_price_per_1m_usd;
            key.spent_today_usd += cost;
            key.spent_month_usd += cost;
            (cost, 0.0)
        };

        let rec = UsageRecord {
            profile_slug: profile_slug.to_string(),
            app_id,
            provider_id: key.provider_id.clone(),
            key_id: key.id.clone(),
            billing_tag: key.billing_tag.clone(),
            remote_model_id: remote_model_id.to_string(),
            prompt_tokens,
            completion_tokens,
            computed_cost_usd,
            estimated_saved_usd,
            latency_ms,
            http_status,
            failover_triggered,
        };
        // Settle the selection-time reservation: actual usage is now committed.
        // (The request was already counted in rpm_window at reservation time.)
        self.release_key_reservation(key_id, res_tokens, res_cost_usd);
        self.release_model_reservation(key_id, remote_model_id, res_tokens);
        Some(rec)
    }

    /// Legacy Stage 1 helpers preserved so existing server.rs compiles unchanged
    pub fn refresh_bucket_status(&mut self, bucket_id: &str, now_utc: DateTime<Utc>) {
        let Some(bucket) = self.buckets.get_mut(bucket_id) else {
            return;
        };
        let tz_name = self
            .accounts
            .get(&bucket.account_id)
            .map(|a| a.reset_timezone.as_str())
            .unwrap_or("UTC");
        let tz = Tz::from_str(tz_name).unwrap_or(chrono_tz::UTC);
        let today_local = now_utc.with_timezone(&tz).format("%Y-%m-%d").to_string();

        if bucket.last_reset_date.as_deref() != Some(&today_local) {
            bucket.used_requests_today = 0;
            bucket.used_tokens_today = 0;
            bucket.last_reset_date = Some(today_local);
            if bucket.status == BucketStatus::HardExhausted {
                bucket.status = BucketStatus::Healthy;
                bucket.cooldown_until_utc = None;
            }
        }
    }

    pub fn select_candidates(
        &mut self,
        profile_slug: &str,
        req: &IncomingRequirements,
    ) -> Vec<(ModelEntry, ProviderAccount)> {
        let now = Utc::now();
        let Some(profile) = self.profiles_by_slug.get(profile_slug).cloned() else {
            return vec![];
        };
        let mut results = Vec::new();
        for model_id in &profile.ordered_model_ids {
            let Some(model) = self.models.get(model_id).cloned() else { continue };
            self.refresh_bucket_status(&model.bucket_id, now);
            let Some(bucket) = self.buckets.get(&model.bucket_id) else { continue };
            if bucket.status != BucketStatus::Healthy { continue }
            let Some(account) = self.accounts.get(&model.account_id).cloned() else { continue };
            if !account.is_enabled { continue }
            if req.needs_vision && !model.capabilities.vision { continue }
            if req.needs_tools && !model.capabilities.tools { continue }
            results.push((model, account));
        }
        results
    }

    pub fn mark_soft_cooldown(&mut self, bucket_id: &str, seconds: i64) {
        if let Some(b) = self.buckets.get_mut(bucket_id) {
            b.status = BucketStatus::SoftCooldown;
            b.cooldown_until_utc = Some((Utc::now() + Duration::seconds(seconds)).to_rfc3339());
        }
        if let Some(k) = self.api_keys.get_mut(bucket_id) {
            k.status = BucketStatus::SoftCooldown;
            k.cooldown_until_utc = Some((Utc::now() + Duration::seconds(seconds)).to_rfc3339());
        }
    }

    pub fn mark_hard_exhausted(&mut self, bucket_id: &str) {
        if let Some(b) = self.buckets.get_mut(bucket_id) {
            b.status = BucketStatus::HardExhausted;
            b.cooldown_until_utc = None;
        }
        if let Some(k) = self.api_keys.get_mut(bucket_id) {
            k.status = BucketStatus::HardExhausted;
            k.cooldown_until_utc = None;
        }
    }

    /// Hard exhaustion with a provider-advertised reset time (from rate-limit headers).
    pub fn mark_hard_exhausted_until(&mut self, bucket_id: &str, seconds: i64) {
        let until = (Utc::now() + Duration::seconds(seconds)).to_rfc3339();
        if let Some(b) = self.buckets.get_mut(bucket_id) {
            b.status = BucketStatus::HardExhausted;
            b.cooldown_until_utc = Some(until.clone());
        }
        if let Some(k) = self.api_keys.get_mut(bucket_id) {
            k.status = BucketStatus::HardExhausted;
            k.cooldown_until_utc = Some(until);
        }
    }

    pub fn mark_error_disabled(&mut self, bucket_id: &str) {
        if let Some(b) = self.buckets.get_mut(bucket_id) {
            b.status = BucketStatus::ErrorDisabled;
        }
        if let Some(k) = self.api_keys.get_mut(bucket_id) {
            k.status = BucketStatus::ErrorDisabled;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ModelCapabilities, ModelQuota, MultiKeyPolicy};

    #[test]
    fn free_card_required_key_hard_stops_at_95_percent_with_zero_charge() {
        let prov = ProviderDef {
            id: "p-brave".into(),
            name: "Brave Search".into(),
            category: "search".into(),
            billing_mode: BillingTag::Free,
            req_type: RequirementType::CardRequired,
            req_details: "Card required".into(),
            safe_procedure: "Hard stop at 95%".into(),
            traps: vec![],
            multi_key_policy: MultiKeyPolicy::Prohibited,
            multi_key_note: "".into(),
            base_url: "https://api.search.brave.com".into(),
            reset_timezone: "UTC".into(),
            trains_on_free_data: false,
            is_enabled: true,
            protocol: "openai".into(),
        };
        let mut key = ApiKeyConfig {
            id: "k-brave".into(),
            provider_id: "p-brave".into(),
            key_name: "Brave Free".into(),
            billing_tag: BillingTag::Free,
            keychain_ref: "ref-1".into(),
model_limits: HashMap::new(),
            secret_masked: "bsa...1".into(),
            zero_charge_guard: false, // Will be forced to true by enforce_invariants()
            zero_charge_hard_stop_pct: 0.95,
            rpm_limit: Some(50),
            rpd_limit: Some(1000),
            tpm_limit: None,
            tpd_limit: None,
            monthly_budget_usd: 0.0,
            daily_budget_usd: 0.0,
            input_price_per_1m_usd: 0.0,
            output_price_per_1m_usd: 0.0,
            cap_action: CapAction::WarnOnly, // Will be forced to StopAndFailover
            status: BucketStatus::Healthy,
            cooldown_until_utc: None,
            used_requests_today: 950,
            used_tokens_today: 0,
            spent_today_usd: 0.0,
            spent_month_usd: 0.0,
            last_reset_date: None,
            last_reset_month: None,
            is_enabled: true,
        };
        key.enforce_invariants();
        assert!(key.zero_charge_guard);
        assert_eq!(key.cap_action, CapAction::StopAndFailover);

        let decision = RouterState::evaluate_key_guard(&key, &prov, &IncomingRequirements::default());
        assert!(matches!(decision, KeyGuardDecision::BlockAndFailover(_)));
    }

    #[test]
    fn duplicate_model_across_multiple_keys_and_paid_fallback() {
        let mut state = RouterState::default();
        let now_str = Utc::now().format("%Y-%m-%d").to_string();
        state.providers.insert("p-cf".into(), ProviderDef {
            id: "p-cf".into(), name: "Cloudflare".into(), category: "llm".into(),
            billing_mode: BillingTag::Free, req_type: RequirementType::NoCard,
            req_details: "".into(), safe_procedure: "".into(), traps: vec![],
            multi_key_policy: MultiKeyPolicy::Allowed, multi_key_note: "".into(),
            base_url: "https://cf".into(), reset_timezone: "UTC".into(),
            trains_on_free_data: false, is_enabled: true, protocol: "openai".into(),
        });
        for idx in 1..=2 {
            state.api_keys.insert(format!("k-cf-{idx}"), ApiKeyConfig {
                id: format!("k-cf-{idx}"), provider_id: "p-cf".into(),
                key_name: format!("CF Key #{idx}"), billing_tag: BillingTag::Free,
                keychain_ref: format!("ref-cf-{idx}"), secret_masked: "cf...".into(),
model_limits: HashMap::new(),
                zero_charge_guard: true, zero_charge_hard_stop_pct: 1.0,
                rpm_limit: Some(60), rpd_limit: Some(100), tpm_limit: None, tpd_limit: None,
                monthly_budget_usd: 0.0, daily_budget_usd: 0.0,
                input_price_per_1m_usd: 0.0, output_price_per_1m_usd: 0.0,
                cap_action: CapAction::StopAndFailover, status: BucketStatus::Healthy,
                cooldown_until_utc: None, used_requests_today: 0, used_tokens_today: 0,
                spent_today_usd: 0.0, spent_month_usd: 0.0,
                last_reset_date: Some(now_str.clone()), last_reset_month: None, is_enabled: true,
            });
        }
        state.profiles_by_slug.insert("coding".into(), RoutingProfile {
            id: "l-1".into(), slug: "coding".into(), title: "Coding".into(),
            filter_tags: vec![], min_context_window: 0, enforce_filter_mode: "off".into(),
            no_consecutive_prov: false, strict_unique_prov: false, no_training_only: false,
            ttft_timeout_ms: 10000, ordered_model_ids: vec![],
            ordered_key_items: vec![
                ProfileKeyItem { id: "i1".into(), provider_id: "p-cf".into(), key_id: "k-cf-1".into(), remote_model_id: "gpt-oss-120b".into(), display_name: "GPT-OSS 120B".into(), capabilities: ModelCapabilities::default(), context_window: 128000, is_enabled: true },
                ProfileKeyItem { id: "i2".into(), provider_id: "p-cf".into(), key_id: "k-cf-2".into(), remote_model_id: "gpt-oss-120b".into(), display_name: "GPT-OSS 120B".into(), capabilities: ModelCapabilities::default(), context_window: 128000, is_enabled: true },
            ],
        });
        let cands = state.select_keyed_candidates("coding", &IncomingRequirements::default());
        assert_eq!(cands.len(), 2);
        assert_eq!(cands[0].1.id, "k-cf-1");
        assert_eq!(cands[1].1.id, "k-cf-2");
    }

    #[test]
    fn failover_skips_soft_cooldown_and_hard_exhausted_keys() {
        let mut state = RouterState::default();
        let now_str = Utc::now().format("%Y-%m-%d").to_string();
        state.providers.insert("p-cf".into(), ProviderDef {
            id: "p-cf".into(), name: "Cloudflare".into(), category: "llm".into(),
            billing_mode: BillingTag::Free, req_type: RequirementType::NoCard,
            req_details: "".into(), safe_procedure: "".into(), traps: vec![],
            multi_key_policy: MultiKeyPolicy::Allowed, multi_key_note: "".into(),
            base_url: "https://cf".into(), reset_timezone: "UTC".into(),
            trains_on_free_data: false, is_enabled: true, protocol: "openai".into(),
        });
        for idx in 1..=2 {
            state.api_keys.insert(format!("k-cf-{idx}"), ApiKeyConfig {
                id: format!("k-cf-{idx}"), provider_id: "p-cf".into(),
                key_name: format!("CF Key #{idx}"), billing_tag: BillingTag::Free,
                keychain_ref: format!("ref-cf-{idx}"), secret_masked: "cf...".into(),
model_limits: HashMap::new(),
                zero_charge_guard: true, zero_charge_hard_stop_pct: 1.0,
                rpm_limit: Some(60), rpd_limit: Some(100), tpm_limit: None, tpd_limit: None,
                monthly_budget_usd: 0.0, daily_budget_usd: 0.0,
                input_price_per_1m_usd: 0.0, output_price_per_1m_usd: 0.0,
                cap_action: CapAction::StopAndFailover, status: BucketStatus::Healthy,
                cooldown_until_utc: None, used_requests_today: 0, used_tokens_today: 0,
                spent_today_usd: 0.0, spent_month_usd: 0.0,
                last_reset_date: Some(now_str.clone()), last_reset_month: None, is_enabled: true,
            });
        }
        state.profiles_by_slug.insert("auto".into(), RoutingProfile {
            id: "l-auto".into(), slug: "auto".into(), title: "Auto".into(),
            filter_tags: vec![], min_context_window: 0, enforce_filter_mode: "off".into(),
            no_consecutive_prov: false, strict_unique_prov: false, no_training_only: false,
            ttft_timeout_ms: 10000, ordered_model_ids: vec![],
            ordered_key_items: vec![
                ProfileKeyItem { id: "i1".into(), provider_id: "p-cf".into(), key_id: "k-cf-1".into(), remote_model_id: "m1".into(), display_name: "M1".into(), capabilities: ModelCapabilities::default(), context_window: 32000, is_enabled: true },
                ProfileKeyItem { id: "i2".into(), provider_id: "p-cf".into(), key_id: "k-cf-2".into(), remote_model_id: "m1".into(), display_name: "M1".into(), capabilities: ModelCapabilities::default(), context_window: 32000, is_enabled: true },
            ],
        });

        // Put primary key on soft cooldown -> failover must pick k-cf-2 first
        state.mark_soft_cooldown("k-cf-1", 60);
        let cands = state.select_keyed_candidates("auto", &IncomingRequirements::default());
        assert_eq!(cands.len(), 1);
        assert_eq!(cands[0].1.id, "k-cf-2");

        // Exhaust secondary key -> no healthy candidates remain
        state.mark_hard_exhausted("k-cf-2");
        let empty = state.select_keyed_candidates("auto", &IncomingRequirements::default());
        assert!(empty.is_empty());
    }

    #[test]
    fn paid_key_budget_cap_blocks_or_warns_by_cap_action() {
        let prov = ProviderDef {
            id: "p-openai".into(), name: "OpenAI".into(), category: "llm".into(),
            billing_mode: BillingTag::Paid, req_type: RequirementType::Paid,
            req_details: "".into(), safe_procedure: "".into(), traps: vec![],
            multi_key_policy: MultiKeyPolicy::Allowed, multi_key_note: "".into(),
            base_url: "https://api.openai.com/v1".into(), reset_timezone: "UTC".into(),
            trains_on_free_data: false, is_enabled: true, protocol: "openai".into(),
        };
        let mut key = ApiKeyConfig {
            id: "k-paid".into(), provider_id: "p-openai".into(),
            key_name: "Paid Key".into(), billing_tag: BillingTag::Paid,
            keychain_ref: "ref-paid".into(), secret_masked: "sk-...".into(),
model_limits: HashMap::new(),
            zero_charge_guard: false, zero_charge_hard_stop_pct: 1.0,
            rpm_limit: None, rpd_limit: None, tpm_limit: None, tpd_limit: None,
            monthly_budget_usd: 10.0, daily_budget_usd: 1.0,
            input_price_per_1m_usd: 5.0, output_price_per_1m_usd: 15.0,
            cap_action: CapAction::StopAndFailover, status: BucketStatus::Healthy,
            cooldown_until_utc: None, used_requests_today: 50, used_tokens_today: 50000,
            spent_today_usd: 0.999, spent_month_usd: 2.0,
            last_reset_date: None, last_reset_month: None, is_enabled: true,
        };
        let req = IncomingRequirements { estimated_tokens: 1000, max_output_tokens: 1000, ..Default::default() };

        let d1 = RouterState::evaluate_key_guard(&key, &prov, &req);
        assert!(matches!(d1, KeyGuardDecision::BlockAndFailover(_)));

        key.cap_action = CapAction::WarnOnly;
        let d2 = RouterState::evaluate_key_guard(&key, &prov, &req);
        assert!(matches!(d2, KeyGuardDecision::AllowWithWarning(_)));
    }

    #[test]
    fn record_usage_and_cost_keeps_free_key_at_zero_and_tracks_paid_spend() {
        let mut state = RouterState::default();
        state.api_keys.insert("k-free".into(), ApiKeyConfig {
            id: "k-free".into(), provider_id: "p-1".into(), key_name: "Free".into(),
            billing_tag: BillingTag::Free, keychain_ref: "r1".into(), secret_masked: "".into(),
model_limits: HashMap::new(),
            zero_charge_guard: true, zero_charge_hard_stop_pct: 0.95,
            rpm_limit: None, rpd_limit: None, tpm_limit: None, tpd_limit: None,
            monthly_budget_usd: 0.0, daily_budget_usd: 0.0,
            input_price_per_1m_usd: 0.0, output_price_per_1m_usd: 0.0,
            cap_action: CapAction::StopAndFailover, status: BucketStatus::Healthy,
            cooldown_until_utc: None, used_requests_today: 0, used_tokens_today: 0,
            spent_today_usd: 0.0, spent_month_usd: 0.0,
            last_reset_date: None, last_reset_month: None, is_enabled: true,
        });
        state.api_keys.insert("k-paid".into(), ApiKeyConfig {
            id: "k-paid".into(), provider_id: "p-2".into(), key_name: "Paid".into(),
            billing_tag: BillingTag::Paid, keychain_ref: "r2".into(), secret_masked: "".into(),
model_limits: HashMap::new(),
            zero_charge_guard: false, zero_charge_hard_stop_pct: 1.0,
            rpm_limit: None, rpd_limit: None, tpm_limit: None, tpd_limit: None,
            monthly_budget_usd: 50.0, daily_budget_usd: 10.0,
            input_price_per_1m_usd: 2.0, output_price_per_1m_usd: 8.0,
            cap_action: CapAction::StopAndFailover, status: BucketStatus::Healthy,
            cooldown_until_utc: None, used_requests_today: 0, used_tokens_today: 0,
            spent_today_usd: 0.0, spent_month_usd: 0.0,
            last_reset_date: None, last_reset_month: None, is_enabled: true,
        });

        let rec_free = state.record_usage_and_cost("s", None, "k-free", "m", 1000, 1000, 200, 200, false, 0, 0.0).unwrap();
        assert_eq!(rec_free.computed_cost_usd, 0.0);
        assert!(rec_free.estimated_saved_usd > 0.0);

        let rec_paid = state.record_usage_and_cost("s", None, "k-paid", "m", 500_000, 250_000, 300, 200, false, 0, 0.0).unwrap();
        // 0.5M * $2 + 0.25M * $8 = $1.0 + $2.0 = $3.0
        assert!((rec_paid.computed_cost_usd - 3.0).abs() < 1e-6);
        assert!((state.api_keys["k-paid"].spent_today_usd - 3.0).abs() < 1e-6);
    }

    #[test]
    fn lazy_daily_reset_restores_exhausted_key_on_new_day() {
        let mut state = RouterState::default();
        state.api_keys.insert("k-rst".into(), ApiKeyConfig {
            id: "k-rst".into(), provider_id: "p-1".into(), key_name: "Resettable".into(),
            billing_tag: BillingTag::Free, keychain_ref: "r".into(), secret_masked: "".into(),
model_limits: HashMap::new(),
            zero_charge_guard: true, zero_charge_hard_stop_pct: 0.95,
            rpm_limit: None, rpd_limit: Some(100), tpm_limit: None, tpd_limit: None,
            monthly_budget_usd: 0.0, daily_budget_usd: 0.0,
            input_price_per_1m_usd: 0.0, output_price_per_1m_usd: 0.0,
            cap_action: CapAction::StopAndFailover, status: BucketStatus::HardExhausted,
            cooldown_until_utc: None, used_requests_today: 100, used_tokens_today: 50000,
            spent_today_usd: 0.0, spent_month_usd: 0.0,
            last_reset_date: Some("2020-01-01".into()), last_reset_month: Some("2020-01".into()),
            is_enabled: true,
        });
        state.refresh_key_status("k-rst", Utc::now());
        let k = &state.api_keys["k-rst"];
        assert_eq!(k.status, BucketStatus::Healthy);
        assert_eq!(k.used_requests_today, 0);
        assert_eq!(k.used_tokens_today, 0);
    }

    #[test]
    fn in_flight_reservations_block_concurrent_burst_past_rpd_limit() {
        let mut state = RouterState::default();
        let now_str = Utc::now().format("%Y-%m-%d").to_string();
        state.providers.insert("p-x".into(), ProviderDef {
            id: "p-x".into(), name: "X".into(), category: "llm".into(),
            billing_mode: BillingTag::Free, req_type: RequirementType::NoCard,
            req_details: "".into(), safe_procedure: "".into(), traps: vec![],
            multi_key_policy: MultiKeyPolicy::Allowed, multi_key_note: "".into(),
            base_url: "https://x".into(), reset_timezone: "UTC".into(),
            trains_on_free_data: false, is_enabled: true, protocol: "openai".into(),
        });
        state.api_keys.insert("k-x".into(), ApiKeyConfig {
            id: "k-x".into(), provider_id: "p-x".into(), key_name: "X Key".into(),
            billing_tag: BillingTag::Free, keychain_ref: "r".into(), secret_masked: "".into(),
model_limits: HashMap::new(),
            zero_charge_guard: true, zero_charge_hard_stop_pct: 1.0,
            rpm_limit: None, rpd_limit: Some(2), tpm_limit: None, tpd_limit: None,
            monthly_budget_usd: 0.0, daily_budget_usd: 0.0,
            input_price_per_1m_usd: 0.0, output_price_per_1m_usd: 0.0,
            cap_action: CapAction::StopAndFailover, status: BucketStatus::Healthy,
            cooldown_until_utc: None, used_requests_today: 0, used_tokens_today: 0,
            spent_today_usd: 0.0, spent_month_usd: 0.0,
            last_reset_date: Some(now_str.clone()), last_reset_month: None, is_enabled: true,
        });
        state.profiles_by_slug.insert("race".into(), RoutingProfile {
            id: "l-race".into(), slug: "race".into(), title: "Race".into(),
            filter_tags: vec![], min_context_window: 0, enforce_filter_mode: "off".into(),
            no_consecutive_prov: false, strict_unique_prov: false, no_training_only: false,
            ttft_timeout_ms: 10000, ordered_model_ids: vec![],
            ordered_key_items: vec![
                ProfileKeyItem { id: "r1".into(), provider_id: "p-x".into(), key_id: "k-x".into(), remote_model_id: "m".into(), display_name: "M".into(), capabilities: ModelCapabilities::default(), context_window: 32000, is_enabled: true },
            ],
        });

        // Two selections fill the RPD=2 quota; before the fix, a third concurrent
        // selection (no usage recorded yet) would also pass the guard.
        assert_eq!(state.select_keyed_candidates("race", &IncomingRequirements::default()).len(), 1);
        assert_eq!(state.select_keyed_candidates("race", &IncomingRequirements::default()).len(), 1);
        // Third in-flight request must now be blocked by the outstanding reservations.
        assert!(state.select_keyed_candidates("race", &IncomingRequirements::default()).is_empty());

        // Settling a reservation (request completed) frees the slot again.
        state.release_key_reservation("k-x", 0, 0.0);
        assert_eq!(state.select_keyed_candidates("race", &IncomingRequirements::default()).len(), 1);

        // record_usage_and_cost settles the reservation too, so counters stay exact.
        state.record_usage_and_cost("race", None, "k-x", "m", 100, 50, 40, 200, false, 0, 0.0).unwrap();
        let key = &state.api_keys["k-x"];
        assert_eq!(key.used_requests_today, 1);
        assert_eq!(key.used_tokens_today, 150);
        // Two selections are still in flight (never settled), one was settled by record.
        assert_eq!(state.reservations["k-x"].requests, 1);
    }

    #[test]
    fn per_model_rpd_blocks_only_that_model_same_key() {
        let mut state = RouterState::default();
        let now_str = Utc::now().format("%Y-%m-%d").to_string();
        state.providers.insert("p-g".into(), ProviderDef {
            id: "p-g".into(), name: "Google".into(), category: "llm".into(),
            billing_mode: BillingTag::Free, req_type: RequirementType::NoCard,
            req_details: "".into(), safe_procedure: "".into(), traps: vec![],
            multi_key_policy: MultiKeyPolicy::Allowed, multi_key_note: "".into(),
            base_url: "https://g".into(), reset_timezone: "UTC".into(),
            trains_on_free_data: false, is_enabled: true, protocol: "openai".into(),
        });
        let mut key = ApiKeyConfig {
            id: "k-g".into(), provider_id: "p-g".into(), key_name: "Gemini".into(),
            billing_tag: BillingTag::Free, keychain_ref: "r".into(), secret_masked: "".into(),
            zero_charge_guard: true, zero_charge_hard_stop_pct: 1.0,
            rpm_limit: None, rpd_limit: Some(1000), tpm_limit: None, tpd_limit: None,
            monthly_budget_usd: 0.0, daily_budget_usd: 0.0,
            input_price_per_1m_usd: 0.0, output_price_per_1m_usd: 0.0,
            cap_action: CapAction::StopAndFailover, status: BucketStatus::Healthy,
            cooldown_until_utc: None, used_requests_today: 0, used_tokens_today: 0,
            spent_today_usd: 0.0, spent_month_usd: 0.0,
            last_reset_date: Some(now_str.clone()), last_reset_month: None, is_enabled: true,
            model_limits: HashMap::from([(
                "gemini-flash".to_string(),
                ModelQuota {
                    rpd_limit: Some(1),
                    last_reset_date: Some(now_str.clone()),
                    ..ModelQuota::default()
                },
            )]),
        };
        // Second model on the same key has no per-model limits (key-level only).
        key.model_limits.insert("gemini-pro".to_string(), ModelQuota {
            last_reset_date: Some(now_str.clone()),
            ..ModelQuota::default()
        });
        state.api_keys.insert("k-g".into(), key);
        state.profiles_by_slug.insert("multi".into(), RoutingProfile {
            id: "l-m".into(), slug: "multi".into(), title: "Multi".into(),
            filter_tags: vec![], min_context_window: 0, enforce_filter_mode: "off".into(),
            no_consecutive_prov: false, strict_unique_prov: false, no_training_only: false,
            ttft_timeout_ms: 10000, ordered_model_ids: vec![],
            ordered_key_items: vec![
                ProfileKeyItem { id: "i1".into(), provider_id: "p-g".into(), key_id: "k-g".into(), remote_model_id: "gemini-flash".into(), display_name: "Flash".into(), capabilities: ModelCapabilities::default(), context_window: 32000, is_enabled: true },
                ProfileKeyItem { id: "i2".into(), provider_id: "p-g".into(), key_id: "k-g".into(), remote_model_id: "gemini-pro".into(), display_name: "Pro".into(), capabilities: ModelCapabilities::default(), context_window: 32000, is_enabled: true },
            ],
        });

        // Both models selectable initially.
        let cands = state.select_keyed_candidates("multi", &IncomingRequirements::default());
        assert_eq!(cands.len(), 2);

        // Complete one request on gemini-flash (RPD=1): its per-model quota fills.
        state
            .record_usage_and_cost("multi", None, "k-g", "gemini-flash", 100, 50, 40, 200, false, 200, 0.0)
            .unwrap();

        // gemini-flash must now be excluded while gemini-pro stays available
        // on the very same key.
        let cands = state.select_keyed_candidates("multi", &IncomingRequirements::default());
        assert_eq!(cands.len(), 1, "only the exhausted model must drop out");
        assert_eq!(cands[0].0.remote_model_id, "gemini-pro");
        let mq = &state.api_keys["k-g"].model_limits["gemini-flash"];
        assert_eq!(mq.used_requests_today, 1);
    }

    #[test]
    fn model_cooldown_leaves_other_models_and_key_available() {
        let mut state = RouterState::default();
        let now_str = Utc::now().format("%Y-%m-%d").to_string();
        state.providers.insert("p-g".into(), ProviderDef {
            id: "p-g".into(), name: "Google".into(), category: "llm".into(),
            billing_mode: BillingTag::Free, req_type: RequirementType::NoCard,
            req_details: "".into(), safe_procedure: "".into(), traps: vec![],
            multi_key_policy: MultiKeyPolicy::Allowed, multi_key_note: "".into(),
            base_url: "https://g".into(), reset_timezone: "UTC".into(),
            trains_on_free_data: false, is_enabled: true, protocol: "openai".into(),
        });
        state.api_keys.insert("k-g".into(), ApiKeyConfig {
            id: "k-g".into(), provider_id: "p-g".into(), key_name: "Gemini".into(),
            billing_tag: BillingTag::Free, keychain_ref: "r".into(), secret_masked: "".into(),
            zero_charge_guard: true, zero_charge_hard_stop_pct: 1.0,
            rpm_limit: None, rpd_limit: Some(100), tpm_limit: None, tpd_limit: None,
            monthly_budget_usd: 0.0, daily_budget_usd: 0.0,
            input_price_per_1m_usd: 0.0, output_price_per_1m_usd: 0.0,
            cap_action: CapAction::StopAndFailover, status: BucketStatus::Healthy,
            cooldown_until_utc: None, used_requests_today: 0, used_tokens_today: 0,
            spent_today_usd: 0.0, spent_month_usd: 0.0,
            last_reset_date: Some(now_str.clone()), last_reset_month: None, is_enabled: true,
            model_limits: HashMap::from([(
                "gemini-flash".to_string(),
                ModelQuota { last_reset_date: Some(now_str.clone()), ..ModelQuota::default() },
            )]),
        });
        state.profiles_by_slug.insert("multi".into(), RoutingProfile {
            id: "l-m".into(), slug: "multi".into(), title: "Multi".into(),
            filter_tags: vec![], min_context_window: 0, enforce_filter_mode: "off".into(),
            no_consecutive_prov: false, strict_unique_prov: false, no_training_only: false,
            ttft_timeout_ms: 10000, ordered_model_ids: vec![],
            ordered_key_items: vec![
                ProfileKeyItem { id: "i1".into(), provider_id: "p-g".into(), key_id: "k-g".into(), remote_model_id: "gemini-flash".into(), display_name: "Flash".into(), capabilities: ModelCapabilities::default(), context_window: 32000, is_enabled: true },
                ProfileKeyItem { id: "i2".into(), provider_id: "p-g".into(), key_id: "k-g".into(), remote_model_id: "gemini-pro".into(), display_name: "Pro".into(), capabilities: ModelCapabilities::default(), context_window: 32000, is_enabled: true },
            ],
        });

        // A model-specific 429 cools only gemini-flash.
        state.set_model_cooldown("k-g", "gemini-flash", BucketStatus::HardExhausted, None);
        let cands = state.select_keyed_candidates("multi", &IncomingRequirements::default());
        assert_eq!(cands.len(), 1, "cooled model drops, sibling model on same key survives");
        assert_eq!(cands[0].0.remote_model_id, "gemini-pro");
        assert_eq!(state.api_keys["k-g"].status, BucketStatus::Healthy, "the key itself stays healthy");
    }

    #[test]
    fn free_key_enforces_rpm_tpm_window_and_zero_charge_flag() {
        let prov = ProviderDef {
            id: "p-groq".into(), name: "Groq".into(), category: "llm".into(),
            billing_mode: BillingTag::Free, req_type: RequirementType::NoCard,
            req_details: "".into(), safe_procedure: "".into(), traps: vec![],
            multi_key_policy: MultiKeyPolicy::Allowed, multi_key_note: "".into(),
            base_url: "https://api.groq.com/openai/v1".into(), reset_timezone: "UTC".into(),
            trains_on_free_data: false, is_enabled: true, protocol: "openai".into(),
        };
        let mut key = ApiKeyConfig {
            id: "k-rpm".into(), provider_id: "p-groq".into(), key_name: "Groq".into(),
            billing_tag: BillingTag::Free, keychain_ref: "r".into(), secret_masked: "".into(),
model_limits: HashMap::new(),
            zero_charge_guard: false, zero_charge_hard_stop_pct: 0.95,
            rpm_limit: Some(2), rpd_limit: Some(100), tpm_limit: Some(1000), tpd_limit: Some(50000),
            monthly_budget_usd: 0.0, daily_budget_usd: 0.0,
            input_price_per_1m_usd: 0.0, output_price_per_1m_usd: 0.0,
            cap_action: CapAction::StopAndFailover, status: BucketStatus::Healthy,
            cooldown_until_utc: None, used_requests_today: 0, used_tokens_today: 0,
            spent_today_usd: 0.0, spent_month_usd: 0.0,
            last_reset_date: None, last_reset_month: None, is_enabled: true,
        };
        // Unprotected free key must be blocked immediately
        assert!(matches!(
            RouterState::evaluate_key_guard(&key, &prov, &IncomingRequirements::default()),
            KeyGuardDecision::BlockAndFailover(_)
        ));
        key.zero_charge_guard = true;
        // 2 requests already in window hits rpm_limit=2
        assert!(matches!(
            RouterState::evaluate_key_guard_with_window(&key, &prov, &IncomingRequirements::default(), 2, 100, &KeyReservation::default(), None),
            KeyGuardDecision::BlockAndFailover(_)
        ));
        // 900 tokens + 200 incoming exceeds tpm_limit=1000
        let big_req = IncomingRequirements { estimated_tokens: 200, ..Default::default() };
        assert!(matches!(
            RouterState::evaluate_key_guard_with_window(&key, &prov, &big_req, 1, 900, &KeyReservation::default(), None),
            KeyGuardDecision::BlockAndFailover(_)
        ));
    }
}
