-- Migration 003: Per-model quota limits inside a single API key.
-- Some providers (e.g. Google Gemini) grant each model its own separate daily
-- and per-minute quotas on the SAME API key. Users can now define independent
-- limits per (key, remote_model), with independent runtime counters and cooldown
-- state, persisted across restarts.

-- 1. Static per-model limit overrides stored on the key itself (JSON map of
--    remote_model_id -> ModelQuota).
ALTER TABLE api_keys ADD COLUMN model_limits_json TEXT NOT NULL DEFAULT '{}';

-- 2. Live per-model runtime counters/status (the source of truth after a restart).
CREATE TABLE IF NOT EXISTS api_key_model_usage (
    key_id               TEXT NOT NULL REFERENCES api_keys(id) ON DELETE CASCADE,
    remote_model_id      TEXT NOT NULL,
    status               TEXT NOT NULL DEFAULT 'healthy'
                         CHECK (status IN ('healthy', 'soft_cooldown', 'hard_exhausted', 'budget_capped', 'error_disabled')),
    cooldown_until_utc   TEXT,
    used_requests_today  INTEGER NOT NULL DEFAULT 0,
    used_tokens_today    INTEGER NOT NULL DEFAULT 0,
    last_reset_date      TEXT,
    PRIMARY KEY (key_id, remote_model_id)
);

CREATE INDEX IF NOT EXISTS idx_key_model_usage ON api_key_model_usage(key_id);
