-- Migration 005: Native upstream protocols per provider.
-- Providers can now declare which wire protocol the proxy should speak to
-- them: 'openai' (default, OpenAI-compatible chat completions), 'anthropic'
-- (/v1/messages with x-api-key) or 'gemini' (generateContent with
-- x-goog-api-key). Inbound requests stay OpenAI-compatible; the proxy
-- converts per provider.

ALTER TABLE providers ADD COLUMN protocol TEXT NOT NULL DEFAULT 'openai';
