use crate::models::{ModelCapabilities, ModelTraits};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KeyCheckStatus {
    Valid,
    RateLimited,
    InvalidKey,
    EndpointNotFound,
    NetworkError,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredModel {
    pub remote_model_id: String,
    pub display_name: String,
    pub capabilities: ModelCapabilities,
    pub traits: ModelTraits,
    pub context_window: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyVerificationResult {
    pub status: KeyCheckStatus,
    pub ok: bool,
    pub http_status: Option<u16>,
    pub latency_ms: u64,
    pub message_ar: String,
    pub discovered_models: Vec<DiscoveredModel>,
}

/// Resolve {ID}/{ACCOUNT_ID} placeholders in a provider base URL from a combined
/// "ACCOUNT_ID:API_TOKEN" (or "ACCOUNT_ID|API_TOKEN") key. Shared by the proxy
/// request path and the live key-verification path so both hit the exact same URL.
pub fn resolve_provider_credentials(base_url: &str, raw_key: &str) -> Result<(String, String), String> {
    let mut base = base_url.trim().trim_end_matches('/').to_string();
    let mut token = raw_key.trim().to_string();

    if base.contains("{ID}") || base.contains("{ACCOUNT_ID}") {
        if let Some((acct, secret)) = token.split_once(':').or_else(|| token.split_once('|')) {
            let acct_clean = acct.trim();
            let secret_clean = secret.trim();
            if !acct_clean.is_empty() && !secret_clean.is_empty() {
                base = base
                    .replace("{ID}", acct_clean)
                    .replace("{ACCOUNT_ID}", acct_clean);
                token = secret_clean.to_string();
            }
        }
        if base.contains("{ID}") || base.contains("{ACCOUNT_ID}") {
            return Err("يتطلب هذا المزوّد إدخال المفتاح بصيغة ACCOUNT_ID:API_TOKEN لاستبدال {ID} في الرابط.".to_string());
        }
    }

    Ok((base, token))
}

/// Normalize any provider base URL into its canonical `/models` discovery endpoint.
pub fn build_models_endpoint(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.ends_with("/models") {
        trimmed.to_string()
    } else {
        format!("{}/models", trimmed)
    }
}

/// Cloudflare Workers AI does not expose an OpenAI-style `/v1/models` route (it
/// answers HTTP 405). Fall back to the REST model-search endpoint instead:
/// `.../ai/v1/models` -> `.../ai/models/search`.
pub fn cloudflare_rest_models_endpoint(openai_models_endpoint: &str) -> Option<String> {
    if !openai_models_endpoint.contains("cloudflare.com") {
        return None;
    }
    let base = openai_models_endpoint.strip_suffix("/v1/models")?;
    Some(format!("{base}/models/search"))
}

/// Infer human-readable capabilities & traits from a remote model ID so users never
/// accidentally add a text-only model to a Vision/Audio/Image list.
pub fn infer_capabilities_from_id(model_id: &str) -> (ModelCapabilities, ModelTraits, i64) {
    let id = model_id.to_lowercase();
    let mut caps = ModelCapabilities {
        text: true,
        ..Default::default()
    };
    let mut traits = ModelTraits::default();
    let mut ctx = 128_000i64;

    if id.contains("whisper") || id.contains("stt") || id.contains("tts") || id.contains("orpheus") || id.contains("sonic") || id.contains("nova-") || id.contains("audio") {
        caps.text = false;
        caps.audio_in = id.contains("whisper") || id.contains("stt") || id.contains("nova-") || id.contains("transcribe");
        caps.audio_out = id.contains("tts") || id.contains("orpheus") || id.contains("sonic") || id.contains("aura") || id.contains("polly");
        traits.realtime = id.contains("live") || id.contains("sonic") || id.contains("nova");
    }
    if id.contains("flux") || id.contains("stable-image") || id.contains("leonardo") || id.contains("imagen") || id.contains("dall-e") {
        caps.text = false;
        caps.image_gen = true;
    }
    if id.contains("vl") || id.contains("vision") || id.contains("gemini") || id.contains("gpt-5") || id.contains("claude-4") || id.contains("scout") || id.contains("maverick") {
        caps.vision = true;
    }
    if id.contains("live") || id.contains("realtime") {
        traits.realtime = true;
        caps.audio_in = true;
        caps.audio_out = true;
    }
    if id.contains("code") || id.contains("codex") || id.contains("deepseek") || id.contains("qwen") || id.contains("gpt-oss") || id.contains("claude") || id.contains("gemini") {
        traits.coding = true;
        caps.tools = true;
        caps.json = true;
    }
    if id.contains("reason") || id.contains("r1") || id.contains("o3") || id.contains("120b") || id.contains("max") || id.contains("pro") {
        caps.reasoning = true;
    }
    if id.contains("flash") || id.contains("mini") || id.contains("lite") || id.contains("turbo") || id.contains("fast") || id.contains("schnell") {
        traits.fast = true;
    }
    if id.contains("gemini") {
        ctx = 1_000_000;
    } else if id.contains("256k") || id.contains("command-a") {
        ctx = 256_000;
    } else if id.contains("200k") || id.contains("glm-4.7") {
        ctx = 200_000;
    }

    (caps, traits, ctx)
}

/// Parse any standard models payload:
/// - OpenAI envelope: `{ "data": [ { "id": ... } ] }`
/// - Cloudflare REST envelope: `{ "result": [ { "id": 4816, "name": "@cf/..." } ] }`
/// - bare JSON array: `[ { "id": ... } ]`
pub fn parse_models_payload(body: &str) -> Vec<DiscoveredModel> {
    let Ok(v) = serde_json::from_str::<Value>(body) else {
        return vec![];
    };
    let arr = v
        .get("data")
        .and_then(Value::as_array)
        .or_else(|| v.get("result").and_then(Value::as_array))
        .or_else(|| v.as_array());
    let Some(items) = arr else {
        return vec![];
    };

    items
        .iter()
        .filter_map(|m| {
            // OpenAI uses a string "id"; Cloudflare REST uses a numeric "id"
            // with the usable model slug in "name".
            let id = m
                .get("id")
                .and_then(Value::as_str)
                .or_else(|| m.get("name").and_then(Value::as_str))?;
            let ctx = m
                .get("context_window")
                .and_then(Value::as_i64)
                .or_else(|| m.get("context_length").and_then(Value::as_i64));
            let (caps, traits, default_ctx) = infer_capabilities_from_id(id);
            Some(DiscoveredModel {
                display_name: id.to_string(),
                remote_model_id: id.to_string(),
                capabilities: caps,
                traits,
                context_window: ctx.unwrap_or(default_ctx),
            })
        })
        .collect()
}

/// Outcome of a single HTTP probe against a models endpoint.
enum ProbeOutcome {
    Response(u16, String),
    NetworkError(String),
}

async fn probe_models_endpoint(
    client: &reqwest::Client,
    endpoint: &str,
    token: &str,
) -> ProbeOutcome {
    let mut req = client
        .get(endpoint)
        .timeout(Duration::from_secs(10))
        .header("Accept", "application/json");
    if !token.is_empty() {
        req = req.bearer_auth(token);
    }
    match req.send().await {
        Ok(resp) => {
            let code = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            ProbeOutcome::Response(code, body)
        }
        Err(e) => ProbeOutcome::NetworkError(e.to_string()),
    }
}

/// Live key check + `/models` discovery called immediately when a user adds an API key.
pub async fn verify_key_and_discover_models(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
) -> KeyVerificationResult {
    let started = Instant::now();

    // Resolve {ID}/{ACCOUNT_ID} exactly like the proxy request path does, so
    // verification exercises the real URL the proxy will use.
    let (base, token) = match resolve_provider_credentials(base_url, api_key) {
        Ok(pair) => pair,
        Err(msg) => {
            return KeyVerificationResult {
                status: KeyCheckStatus::InvalidKey,
                ok: false,
                http_status: None,
                latency_ms: started.elapsed().as_millis() as u64,
                message_ar: msg,
                discovered_models: vec![],
            };
        }
    };

    let endpoint = build_models_endpoint(&base);
    let mut probe = probe_models_endpoint(client, &endpoint, &token).await;

    // Some gateways (notably Cloudflare Workers AI) have no OpenAI-style /models
    // route and answer 404/405: retry with their REST model-search endpoint.
    if let ProbeOutcome::Response(code, _) = &probe {
        if *code == 405 || *code == 404 {
            if let Some(rest_endpoint) = cloudflare_rest_models_endpoint(&endpoint) {
                probe = probe_models_endpoint(client, &rest_endpoint, &token).await;
            }
        }
    }

    let (status_code, body) = match probe {
        ProbeOutcome::Response(code, body) => (code, body),
        ProbeOutcome::NetworkError(e) => {
            return KeyVerificationResult {
                status: KeyCheckStatus::NetworkError,
                ok: false,
                http_status: None,
                latency_ms: started.elapsed().as_millis() as u64,
                message_ar: format!("تعذر الاتصال بالمزوّد ({}) — تحقق من اتصال الإنترنت أو رابط الخدمة.", e),
                discovered_models: vec![],
            };
        }
    };

    match status_code {
        200..=299 => {
            let models = parse_models_payload(&body);
            KeyVerificationResult {
                status: KeyCheckStatus::Valid,
                ok: true,
                http_status: Some(status_code),
                latency_ms: started.elapsed().as_millis() as u64,
                message_ar: format!(
                    "المفتاح صالح ويعمل بنجاح — تم جلب {} نموذج متاح.",
                    models.len()
                ),
                discovered_models: models,
            }
        }
        401 | 403 => KeyVerificationResult {
            status: KeyCheckStatus::InvalidKey,
            ok: false,
            http_status: Some(status_code),
            latency_ms: started.elapsed().as_millis() as u64,
            message_ar: "المفتاح غير صالح أو منتهي الصلاحية — تأكد من نسخه كاملاً دون مسافات.".into(),
            discovered_models: vec![],
        },
        429 => KeyVerificationResult {
            status: KeyCheckStatus::RateLimited,
            ok: true,
            http_status: Some(status_code),
            latency_ms: started.elapsed().as_millis() as u64,
            message_ar: "المفتاح صالح، لكنه وصل للحد المؤقت للطلبات الآن — سيتفعل تلقائياً فور تجدد الحصة.".into(),
            discovered_models: vec![],
        },
        404 | 405 => KeyVerificationResult {
            status: KeyCheckStatus::EndpointNotFound,
            ok: false,
            http_status: Some(status_code),
            latency_ms: started.elapsed().as_millis() as u64,
            message_ar: "الرابط لا يدعم جلب النماذج تلقائياً (/models) — يمكن حفظ المفتاح وإضافة أسماء النماذج يدوياً من لوحة المزوّد.".into(),
            discovered_models: vec![],
        },
        _ => KeyVerificationResult {
            status: KeyCheckStatus::NetworkError,
            ok: false,
            http_status: Some(status_code),
            latency_ms: started.elapsed().as_millis() as u64,
            message_ar: format!("استجاب المزوّد برمز غير متوقع (HTTP {}).", status_code),
            discovered_models: vec![],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_models_endpoint() {
        assert_eq!(
            build_models_endpoint("https://api.groq.com/openai/v1/"),
            "https://api.groq.com/openai/v1/models"
        );
        assert_eq!(
            build_models_endpoint("https://openrouter.ai/api/v1/models"),
            "https://openrouter.ai/api/v1/models"
        );
    }

    #[test]
    fn resolves_account_id_placeholders_and_rejects_missing_id() {
        let base = "https://api.cloudflare.com/client/v4/accounts/{ID}/ai/v1";
        let (resolved, token) = resolve_provider_credentials(base, "acct12345:cf_secret_tok").unwrap();
        assert_eq!(resolved, "https://api.cloudflare.com/client/v4/accounts/acct12345/ai/v1");
        assert_eq!(token, "cf_secret_tok");

        // {ACCOUNT_ID} variant and "|" separator
        let base2 = "https://api.example.com/{ACCOUNT_ID}/v1";
        let (r2, t2) = resolve_provider_credentials(base2, "acct99|tok_abc").unwrap();
        assert_eq!(r2, "https://api.example.com/acct99/v1");
        assert_eq!(t2, "tok_abc");

        let err = resolve_provider_credentials(base, "only_token_without_account_id");
        assert!(err.is_err());
    }

    #[test]
    fn builds_cloudflare_rest_fallback_endpoint() {
        let openai = "https://api.cloudflare.com/client/v4/accounts/acct1/ai/v1/models";
        assert_eq!(
            cloudflare_rest_models_endpoint(openai).unwrap(),
            "https://api.cloudflare.com/client/v4/accounts/acct1/ai/models/search"
        );
        // Non-Cloudflare or non-matching shapes return None
        assert!(cloudflare_rest_models_endpoint("https://api.groq.com/openai/v1/models").is_none());
        assert!(cloudflare_rest_models_endpoint("https://api.cloudflare.com/client/v4/accounts/a/ai/chat/completions").is_none());
    }

    #[test]
    fn parses_cloudflare_result_envelope_with_numeric_ids() {
        let sample = r#"{
            "success": true,
            "result": [
                { "id": 4816, "name": "@cf/meta/llama-4-scout" },
                { "id": 4820, "name": "@cf/openai/gpt-oss-120b" }
            ]
        }"#;
        let models = parse_models_payload(sample);
        assert_eq!(models.len(), 2);
        assert_eq!(models[0].remote_model_id, "@cf/meta/llama-4-scout");
        assert_eq!(models[1].remote_model_id, "@cf/openai/gpt-oss-120b");
    }

    #[test]
    fn parses_openai_envelope_and_infers_capabilities() {
        let sample = r#"{
            "data": [
                { "id": "gemini-3.8-flash" },
                { "id": "whisper-large-v3-turbo" },
                { "id": "flux-2-dev" }
            ]
        }"#;
        let models = parse_models_payload(sample);
        assert_eq!(models.len(), 3);
        assert!(models[0].capabilities.vision && models[0].traits.fast);
        assert_eq!(models[0].context_window, 1_000_000);
        assert!(models[1].capabilities.audio_in && !models[1].capabilities.text);
        assert!(models[2].capabilities.image_gen && !models[2].capabilities.text);
    }
}
