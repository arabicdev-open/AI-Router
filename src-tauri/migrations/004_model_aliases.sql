-- Migration 004: Model aliases pointing at routing lists.
-- Apps can call the proxy with a stable alias name (e.g. "gpt-4o") and get
-- routed through a full list (failover, ordering, guards) without touching
-- their own model configuration.

CREATE TABLE IF NOT EXISTS model_aliases (
    alias       TEXT PRIMARY KEY,
    target_slug TEXT NOT NULL,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_model_aliases_target ON model_aliases(target_slug);
