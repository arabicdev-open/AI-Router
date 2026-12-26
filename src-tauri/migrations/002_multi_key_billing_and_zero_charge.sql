-- Migration 002: Multi-Key per Provider, Free/Paid Tagging, Zero-Charge ($0.00) Hard-Stop Guard,
-- Duplicate Models Across Keys/Providers, and Per-Model/Key/Provider/App Usage Analytics.

PRAGMA foreign_keys = ON;

-- 1. كتالوج الجهات والمزودين (منفصل عن المفاتيح لدعم تعدد المفاتيح لكل مزود)
CREATE TABLE IF NOT EXISTS providers (
    id                  TEXT PRIMARY KEY,
    name                TEXT NOT NULL,
    category            TEXT NOT NULL DEFAULT 'llm',       -- llm | audio | image | search
    billing_mode        TEXT NOT NULL DEFAULT 'free'
                        CHECK (billing_mode IN ('free', 'paid')),
    req_type            TEXT NOT NULL DEFAULT 'no_card'
                        CHECK (req_type IN ('no_card', 'card_required', 'custom_terms', 'geo_restricted', 'paid')),
    req_details         TEXT NOT NULL DEFAULT '',
    safe_procedure      TEXT NOT NULL DEFAULT '',
    traps_json          TEXT NOT NULL DEFAULT '[]',
    multi_key_policy    TEXT NOT NULL DEFAULT 'allowed'
                        CHECK (multi_key_policy IN ('allowed', 'prohibited')),
    multi_key_note      TEXT NOT NULL DEFAULT '',
    base_url            TEXT NOT NULL,
    reset_timezone      TEXT NOT NULL DEFAULT 'UTC',
    trains_on_free_data INTEGER NOT NULL DEFAULT 0,
    is_builtin          INTEGER NOT NULL DEFAULT 0,
    is_enabled          INTEGER NOT NULL DEFAULT 1,
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now'))
);

-- 2. جدول المفاتيح المتعددة لكل مزود مع وسم (مجاني/مدفوع) وحماية 0 سنت الإجبارية للمجاني
CREATE TABLE IF NOT EXISTS api_keys (
    id                        TEXT PRIMARY KEY,
    provider_id               TEXT NOT NULL REFERENCES providers(id) ON DELETE CASCADE,
    key_name                  TEXT NOT NULL,
    billing_tag               TEXT NOT NULL DEFAULT 'free'
                              CHECK (billing_tag IN ('free', 'paid')),
    keychain_ref              TEXT NOT NULL UNIQUE,
    secret_masked             TEXT NOT NULL DEFAULT '***',
    -- حماية 0 سنت إجبارية على مستوى قاعدة البيانات لكل مفتاح مجاني
    zero_charge_guard         INTEGER NOT NULL DEFAULT 1,
    zero_charge_hard_stop_pct REAL NOT NULL DEFAULT 0.95
                              CHECK (zero_charge_hard_stop_pct > 0.0 AND zero_charge_hard_stop_pct <= 1.0),
    -- حدود السرعة والطلبات والتوكنات
    rpm_limit                 INTEGER,
    rpd_limit                 INTEGER,
    tpm_limit                 INTEGER,
    tpd_limit                 INTEGER,
    -- تخصيص وإدارة المفاتيح المدفوعة بالكامل
    monthly_budget_usd        REAL NOT NULL DEFAULT 0.0,
    daily_budget_usd          REAL NOT NULL DEFAULT 0.0,
    input_price_per_1m_usd    REAL NOT NULL DEFAULT 0.0,
    output_price_per_1m_usd   REAL NOT NULL DEFAULT 0.0,
    cap_action                TEXT NOT NULL DEFAULT 'stop_and_failover'
                              CHECK (cap_action IN ('stop_and_failover', 'warn_only')),
    -- العدادات الحية والحالة
    status                    TEXT NOT NULL DEFAULT 'healthy'
                              CHECK (status IN ('healthy', 'soft_cooldown', 'hard_exhausted', 'budget_capped', 'error_disabled')),
    cooldown_until_utc        TEXT,
    used_requests_today       INTEGER NOT NULL DEFAULT 0,
    used_tokens_today         INTEGER NOT NULL DEFAULT 0,
    spent_today_usd           REAL NOT NULL DEFAULT 0.0,
    spent_month_usd           REAL NOT NULL DEFAULT 0.0,
    last_reset_date           TEXT,
    last_reset_month          TEXT,
    is_enabled                INTEGER NOT NULL DEFAULT 1,
    created_at                TEXT NOT NULL DEFAULT (datetime('now')),
    -- ضمان رياضي: أي مفتاح موسوم بـ free يجب أن تبقى حماية 0 سنت مفعّلة وإجراء السقف إيقافاً صلباً
    CHECK (billing_tag != 'free' OR (zero_charge_guard = 1 AND cap_action = 'stop_and_failover'))
);

-- 3. عناصر القوائم المرتبطة بالمفتاح والمزود (يسمح بتكرار نفس النموذج 10+ مرات من مفاتيح أو مزودين مختلفين)
CREATE TABLE IF NOT EXISTS profile_key_items (
    id                  TEXT PRIMARY KEY,
    profile_id          TEXT NOT NULL REFERENCES routing_profiles(id) ON DELETE CASCADE,
    provider_id         TEXT NOT NULL REFERENCES providers(id) ON DELETE CASCADE,
    key_id              TEXT NOT NULL REFERENCES api_keys(id) ON DELETE CASCADE,
    remote_model_id     TEXT NOT NULL,
    display_name        TEXT NOT NULL,
    priority_order      REAL NOT NULL,
    is_enabled          INTEGER NOT NULL DEFAULT 1
);

-- 4. التطبيقات الخارجية المرتبطة بالبروكسي المحلي
CREATE TABLE IF NOT EXISTS connected_apps (
    id                   TEXT PRIMARY KEY,
    app_name             TEXT NOT NULL UNIQUE,
    client_header_token  TEXT,
    default_profile_slug TEXT,
    created_at           TEXT NOT NULL DEFAULT (datetime('now'))
);

-- 5. سجل الاستهلاك التفصيلي (لكل نموذج ومفتاح ومزود وتطبيق مرتبط)
CREATE TABLE IF NOT EXISTS usage_ledger (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp_utc       TEXT NOT NULL DEFAULT (datetime('now')),
    profile_slug        TEXT NOT NULL,
    app_id              TEXT REFERENCES connected_apps(id) ON DELETE SET NULL,
    provider_id         TEXT NOT NULL REFERENCES providers(id) ON DELETE CASCADE,
    key_id              TEXT NOT NULL REFERENCES api_keys(id) ON DELETE CASCADE,
    billing_tag         TEXT NOT NULL CHECK (billing_tag IN ('free', 'paid')),
    remote_model_id     TEXT NOT NULL,
    prompt_tokens       INTEGER NOT NULL DEFAULT 0,
    completion_tokens   INTEGER NOT NULL DEFAULT 0,
    computed_cost_usd   REAL NOT NULL DEFAULT 0.0,
    estimated_saved_usd REAL NOT NULL DEFAULT 0.0,
    latency_ms          INTEGER NOT NULL DEFAULT 0,
    http_status         INTEGER NOT NULL DEFAULT 200,
    failover_triggered  INTEGER NOT NULL DEFAULT 0
);

-- فهارس الأداء العالي
CREATE INDEX IF NOT EXISTS idx_api_keys_provider      ON api_keys(provider_id, billing_tag, is_enabled);
CREATE INDEX IF NOT EXISTS idx_profile_key_items_ord  ON profile_key_items(profile_id, priority_order);
CREATE INDEX IF NOT EXISTS idx_usage_ledger_time      ON usage_ledger(timestamp_utc DESC);
CREATE INDEX IF NOT EXISTS idx_usage_ledger_key       ON usage_ledger(key_id, billing_tag);
CREATE INDEX IF NOT EXISTS idx_usage_ledger_app       ON usage_ledger(app_id);

-- عروض SQL جاهزة لصفحة الاستهلاك والإحصائيات
CREATE VIEW IF NOT EXISTS v_usage_by_key AS
SELECT
    k.id AS key_id,
    k.key_name,
    p.name AS provider_name,
    k.billing_tag,
    COUNT(u.id) AS total_requests,
    COALESCE(SUM(u.prompt_tokens + u.completion_tokens), 0) AS total_tokens,
    COALESCE(SUM(u.computed_cost_usd), 0.0) AS total_cost_usd,
    COALESCE(SUM(u.estimated_saved_usd), 0.0) AS total_saved_usd,
    COALESCE(AVG(u.latency_ms), 0.0) AS avg_latency_ms
FROM api_keys k
JOIN providers p ON p.id = k.provider_id
LEFT JOIN usage_ledger u ON u.key_id = k.id
GROUP BY k.id;

CREATE VIEW IF NOT EXISTS v_usage_by_model AS
SELECT
    u.remote_model_id,
    p.name AS provider_name,
    k.key_name,
    u.billing_tag,
    COUNT(u.id) AS total_requests,
    SUM(u.prompt_tokens + u.completion_tokens) AS total_tokens,
    SUM(u.computed_cost_usd) AS total_cost_usd,
    AVG(u.latency_ms) AS avg_latency_ms
FROM usage_ledger u
JOIN providers p ON p.id = u.provider_id
JOIN api_keys k ON k.id = u.key_id
GROUP BY u.remote_model_id, u.key_id;

CREATE VIEW IF NOT EXISTS v_usage_by_provider AS
SELECT
    p.id AS provider_id,
    p.name AS provider_name,
    p.req_type,
    COUNT(DISTINCT k.id) AS keys_count,
    COUNT(u.id) AS total_requests,
    COALESCE(SUM(u.prompt_tokens + u.completion_tokens), 0) AS total_tokens,
    COALESCE(SUM(u.computed_cost_usd), 0.0) AS total_cost_usd
FROM providers p
LEFT JOIN api_keys k ON k.provider_id = p.id
LEFT JOIN usage_ledger u ON u.provider_id = p.id
GROUP BY p.id;

CREATE VIEW IF NOT EXISTS v_usage_by_app AS
SELECT
    a.id AS app_id,
    a.app_name,
    a.default_profile_slug,
    COUNT(u.id) AS total_requests,
    COALESCE(SUM(u.prompt_tokens + u.completion_tokens), 0) AS total_tokens,
    COALESCE(SUM(u.computed_cost_usd), 0.0) AS total_cost_usd,
    COALESCE(SUM(u.estimated_saved_usd), 0.0) AS total_saved_usd
FROM connected_apps a
LEFT JOIN usage_ledger u ON u.app_id = a.id
GROUP BY a.id;
