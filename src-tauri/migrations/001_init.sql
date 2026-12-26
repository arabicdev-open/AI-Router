PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

-- 1. حسابات المزودين والمفاتيح
CREATE TABLE IF NOT EXISTS provider_accounts (
    id                  TEXT PRIMARY KEY,
    name                TEXT NOT NULL,
    provider_type       TEXT NOT NULL,
    base_url            TEXT NOT NULL,
    keychain_ref        TEXT NOT NULL UNIQUE,
    reset_timezone      TEXT NOT NULL DEFAULT 'UTC',
    trains_on_free_data INTEGER NOT NULL DEFAULT 0,
    is_enabled          INTEGER NOT NULL DEFAULT 1,
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now'))
);

-- 2. سلال الحصص المستقلة داخل المفتاح الواحد (Quota Buckets)
CREATE TABLE IF NOT EXISTS quota_buckets (
    id                  TEXT PRIMARY KEY,
    account_id          TEXT NOT NULL REFERENCES provider_accounts(id) ON DELETE CASCADE,
    bucket_name         TEXT NOT NULL,
    scope_type          TEXT NOT NULL DEFAULT 'model_group',
    rpm_limit           INTEGER,
    rpd_limit           INTEGER,
    tpm_limit           INTEGER,
    tpd_limit           INTEGER,
    custom_unit_name    TEXT,
    custom_daily_limit  INTEGER,
    status              TEXT NOT NULL DEFAULT 'healthy',
    cooldown_until_utc  TEXT,
    used_requests_today INTEGER NOT NULL DEFAULT 0,
    used_tokens_today   INTEGER NOT NULL DEFAULT 0,
    last_reset_date     TEXT,
    last_error_code     INTEGER,
    last_error_message  TEXT
);

-- 3. كتالوج النماذج بجميع القدرات والسمات
CREATE TABLE IF NOT EXISTS models (
    id                  TEXT PRIMARY KEY,
    account_id          TEXT NOT NULL REFERENCES provider_accounts(id) ON DELETE CASCADE,
    bucket_id           TEXT NOT NULL REFERENCES quota_buckets(id) ON DELETE RESTRICT,
    remote_model_id     TEXT NOT NULL,
    display_name        TEXT NOT NULL,
    is_selected         INTEGER NOT NULL DEFAULT 0,
    cap_text            INTEGER NOT NULL DEFAULT 1,
    cap_vision          INTEGER NOT NULL DEFAULT 0,
    cap_image_gen       INTEGER NOT NULL DEFAULT 0,
    cap_video           INTEGER NOT NULL DEFAULT 0,
    cap_audio_in        INTEGER NOT NULL DEFAULT 0,
    cap_audio_out       INTEGER NOT NULL DEFAULT 0,
    cap_tools           INTEGER NOT NULL DEFAULT 0,
    cap_reasoning       INTEGER NOT NULL DEFAULT 0,
    cap_json            INTEGER NOT NULL DEFAULT 0,
    tag_coding          INTEGER NOT NULL DEFAULT 0,
    tag_fast            INTEGER NOT NULL DEFAULT 0,
    tag_realtime        INTEGER NOT NULL DEFAULT 0,
    context_window      INTEGER NOT NULL DEFAULT 32768,
    max_output_tokens   INTEGER,
    capability_source   TEXT NOT NULL DEFAULT 'inferred',
    is_verified_caps    INTEGER NOT NULL DEFAULT 0,
    UNIQUE(account_id, remote_model_id)
);

-- 4. القوائم الحرة التي ينشئها المستخدم
CREATE TABLE IF NOT EXISTS routing_profiles (
    id                  TEXT PRIMARY KEY,
    slug                TEXT NOT NULL UNIQUE,
    title               TEXT NOT NULL,
    description         TEXT,
    filter_tags_json    TEXT NOT NULL DEFAULT '[]',
    min_context_window  INTEGER NOT NULL DEFAULT 0,
    enforce_filter_mode TEXT NOT NULL DEFAULT 'warn',
    no_consecutive_prov INTEGER NOT NULL DEFAULT 1,
    strict_unique_prov  INTEGER NOT NULL DEFAULT 0,
    no_training_only    INTEGER NOT NULL DEFAULT 0,
    routing_strategy    TEXT NOT NULL DEFAULT 'failover',
    ttft_timeout_ms     INTEGER NOT NULL DEFAULT 10000,
    created_at          TEXT NOT NULL DEFAULT (datetime('now'))
);

-- 5. عناصر وترتيب النماذج داخل القائمة (Fractional indexing بدون تعارض UNIQUE)
CREATE TABLE IF NOT EXISTS profile_items (
    id                  TEXT PRIMARY KEY,
    profile_id          TEXT NOT NULL REFERENCES routing_profiles(id) ON DELETE CASCADE,
    model_id            TEXT NOT NULL REFERENCES models(id) ON DELETE CASCADE,
    priority_order      REAL NOT NULL,
    is_enabled          INTEGER NOT NULL DEFAULT 1,
    UNIQUE(profile_id, model_id)
);

-- 6. سجل الطلبات والتبديلات
CREATE TABLE IF NOT EXISTS request_logs (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp_utc       TEXT NOT NULL DEFAULT (datetime('now')),
    profile_slug        TEXT NOT NULL,
    client_protocol     TEXT NOT NULL,
    selected_model_id   TEXT REFERENCES models(id) ON DELETE SET NULL,
    fallback_count      INTEGER NOT NULL DEFAULT 0,
    fallback_reason     TEXT,
    http_status         INTEGER NOT NULL,
    ttft_ms             INTEGER,
    total_latency_ms    INTEGER,
    prompt_tokens       INTEGER,
    completion_tokens   INTEGER
);

CREATE TABLE IF NOT EXISTS app_settings (
    key                 TEXT PRIMARY KEY,
    value               TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_models_account_selected ON models(account_id, is_selected);
CREATE INDEX IF NOT EXISTS idx_buckets_status_cooldown ON quota_buckets(status, cooldown_until_utc);
CREATE INDEX IF NOT EXISTS idx_profile_items_order     ON profile_items(profile_id, priority_order);
CREATE INDEX IF NOT EXISTS idx_logs_timestamp          ON request_logs(timestamp_utc DESC);
CREATE INDEX IF NOT EXISTS idx_logs_profile            ON request_logs(profile_slug);
