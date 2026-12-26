use crate::models::{ModelCapabilities, ModelTraits};
use serde::{Deserialize, Serialize};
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

#[derive(Debug, Deserialize)]
struct OpenAiModelsEnvelope {
    data: Vec<RawRemoteModel>,
}

#[derive(Debug, Deserialize)]
struct RawRemoteModel {
    id: String,
    #[serde(default)]
    context_window: Option<i64>,
    #[serde(default)]
    context_length: Option<i64>,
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

/// Parse OpenAI-standard `{ "data": [...] }` or bare JSON array `[...]` response bodies.
pub fn parse_models_payload(body: &str) -> Vec<DiscoveredModel> {
    let raw_list: Vec<RawRemoteModel> =
        if let Ok(env) = serde_json::from_str::<OpenAiModelsEnvelope>(body) {
            env.data
        } else if let Ok(arr) = serde_json::from_str::<Vec<RawRemoteModel>>(body) {
            arr
        } else {
            return vec![];
        };

    raw_list
        .into_iter()
        .map(|m| {
            let (caps, traits, default_ctx) = infer_capabilities_from_id(&m.id);
            let ctx = m.context_window.or(m.context_length).unwrap_or(default_ctx);
            DiscoveredModel {
                display_name: m.id.clone(),
                remote_model_id: m.id,
                capabilities: caps,
                traits,
                context_window: ctx,
            }
        })
        .collect()
}

/// Live key check + `/v1/models` discovery called immediately when a user adds an API key.
pub async fn verify_key_and_discover_models(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
) -> KeyVerificationResult {
    let endpoint = build_models_endpoint(base_url);
    let started = Instant::now();

    let mut req = client
        .get(&endpoint)
        .timeout(Duration::from_secs(10))
        .header("Accept", "application/json");

    if !api_key.trim().is_empty() {
        req = req.bearer_auth(api_key.trim());
    }

    match req.send().await {
        Ok(resp) => {
            let status_code = resp.status().as_u16();
            let latency_ms = started.elapsed().as_millis() as u64;
            let body = resp.text().await.unwrap_or_default();

            match status_code {
                200..=299 => {
                    let models = parse_models_payload(&body);
                    KeyVerificationResult {
                        status: KeyCheckStatus::Valid,
                        ok: true,
                        http_status: Some(status_code),
                        latency_ms,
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
                    latency_ms,
                    message_ar: "المفتاح غير صالح أو منتهي الصلاحية — تأكد من نسخه كاملاً دون مسافات.".into(),
                    discovered_models: vec![],
                },
                429 => KeyVerificationResult {
                    status: KeyCheckStatus::RateLimited,
                    ok: true,
                    http_status: Some(status_code),
                    latency_ms,
                    message_ar: "المفتاح صالح، لكنه وصل للحد المؤقت للطلبات الآن — سيتفعل تلقائياً فور تجدد الحصة.".into(),
                    discovered_models: vec![],
                },
                404 => KeyVerificationResult {
                    status: KeyCheckStatus::EndpointNotFound,
                    ok: false,
                    http_status: Some(status_code),
                    latency_ms,
                    message_ar: "رابط المزوّد لا يدعم نقطة /models تلقائياً — يمكنك إضافة أسماء النماذج يدوياً.".into(),
                    discovered_models: vec![],
                },
                _ => KeyVerificationResult {
                    status: KeyCheckStatus::NetworkError,
                    ok: false,
                    http_status: Some(status_code),
                    latency_ms,
                    message_ar: format!("استجاب المزوّد برمز غير متوقع (HTTP {}).", status_code),
                    discovered_models: vec![],
                },
            }
        }
        Err(e) => KeyVerificationResult {
            status: KeyCheckStatus::NetworkError,
            ok: false,
            http_status: None,
            latency_ms: started.elapsed().as_millis() as u64,
            message_ar: format!("تعذر الاتصال بالمزوّد ({}) — تحقق من اتصال الإنترنت أو رابط الخدمة.", e),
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
