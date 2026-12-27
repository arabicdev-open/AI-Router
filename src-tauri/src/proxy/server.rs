use crate::db;
use crate::keychain::SecretStore;
use crate::models::BucketStatus;
use crate::proxy::media::{self, MediaKind};
use crate::proxy::ratelimit;
use crate::proxy::router::{IncomingRequirements, RouterState};
use axum::{
    body::{Body, Bytes},
    extract::{DefaultBodyLimit, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{Duration, Utc};
use futures::TryStreamExt;
use serde_json::{json, Value};
use sqlx::SqlitePool;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock;

pub struct ProxyContext {
    pub router_state: Arc<RwLock<RouterState>>,
    pub secrets: Arc<SecretStore>,
    pub local_bearer_token: String,
    pub http_client: reqwest::Client,
    pub db_pool: Arc<RwLock<Option<SqlitePool>>>,
}

pub fn build_router(ctx: Arc<ProxyContext>) -> Router {
    // Media uploads (audio files, image edits) can be large.
    const MEDIA_BODY_LIMIT: usize = 64 * 1024 * 1024;
    Router::new()
        .route("/health", get(health_check))
        .route("/v1/models", get(list_virtual_models))
        .route("/v1/chat/completions", post(chat_completions_proxy))
        .route("/v1/embeddings", post(embeddings_proxy))
        .route(
            "/v1/audio/transcriptions",
            post(audio_transcriptions_proxy).layer(DefaultBodyLimit::max(MEDIA_BODY_LIMIT)),
        )
        .route(
            "/v1/audio/translations",
            post(audio_translations_proxy).layer(DefaultBodyLimit::max(MEDIA_BODY_LIMIT)),
        )
        .route(
            "/v1/audio/speech",
            post(audio_speech_proxy).layer(DefaultBodyLimit::max(MEDIA_BODY_LIMIT)),
        )
        .route(
            "/v1/images/generations",
            post(images_generations_proxy).layer(DefaultBodyLimit::max(MEDIA_BODY_LIMIT)),
        )
        .route(
            "/v1/images/edits",
            post(images_edits_proxy).layer(DefaultBodyLimit::max(MEDIA_BODY_LIMIT)),
        )
        .with_state(ctx)
}

/// Constant-time byte-slice equality: no early exit on the first differing byte,
/// so the comparison does not leak a timing side channel (CWE-208).
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let mut diff = a.len() ^ b.len();
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= (*x ^ *y) as usize;
    }
    diff == 0
}

fn check_auth(headers: &HeaderMap, expected_token: &str) -> bool {
    let supplied = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .or_else(|| {
            headers
                .get("x-api-key")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
        });
    match supplied {
        Some(token) => constant_time_eq(token.as_bytes(), expected_token.as_bytes()),
        None => false,
    }
}

fn extract_usage_tokens(body: &str, fallback_prompt: i64) -> (i64, i64) {
    if let Ok(val) = serde_json::from_str::<Value>(body) {
        if let Some(u) = val.get("usage") {
            let p = u
                .get("prompt_tokens")
                .and_then(|v| v.as_i64())
                .unwrap_or(fallback_prompt);
            let c = u
                .get("completion_tokens")
                .and_then(|v| v.as_i64())
                .unwrap_or(256);
            return (p, c);
        }
    }
    (fallback_prompt, 256)
}

async fn health_check(
    State(ctx): State<Arc<ProxyContext>>,
    headers: HeaderMap,
) -> Response {
    if !check_auth(&headers, &ctx.local_bearer_token) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid local API token" })),
        )
            .into_response();
    }
    Json(json!({ "status": "ok", "service": "local-ai-quota-router", "streaming": true }))
        .into_response()
}

async fn list_virtual_models(
    State(ctx): State<Arc<ProxyContext>>,
    headers: HeaderMap,
) -> Response {
    if !check_auth(&headers, &ctx.local_bearer_token) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid local API token" })),
        )
            .into_response();
    }
    let state = ctx.router_state.read().await;
    let mut data: Vec<Value> = state
        .profiles_by_slug
        .values()
        .map(|p| json!({ "id": p.slug, "object": "model", "owned_by": "local-ai-quota-router" }))
        .collect();
    for alias in state.model_aliases.keys() {
        data.push(json!({ "id": alias, "object": "model", "owned_by": "local-ai-quota-router" }));
    }
    Json(json!({ "object": "list", "data": data })).into_response()
}

fn resolve_provider_endpoint_and_key(base_url: &str, raw_key: &str) -> Result<(String, String), String> {
    let (base, token) = crate::discovery::resolve_provider_credentials(base_url, raw_key)?;
    Ok((format!("{base}/chat/completions"), token))
}

// ---------------------------------------------------------------------------
// Media proxy: audio (transcriptions/translations/speech) + images
// (generations/edits) routed through lists like chat, forwarded to
// OpenAI-compatible upstreams. Multipart bodies are spliced at the byte
// level; JSON bodies get the model field rewritten.
// ---------------------------------------------------------------------------

async fn audio_transcriptions_proxy(
    State(ctx): State<Arc<ProxyContext>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    media_proxy(ctx, headers, body, MediaKind::Transcription).await
}

async fn audio_translations_proxy(
    State(ctx): State<Arc<ProxyContext>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    media_proxy(ctx, headers, body, MediaKind::Translation).await
}

async fn audio_speech_proxy(
    State(ctx): State<Arc<ProxyContext>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    media_proxy(ctx, headers, body, MediaKind::Speech).await
}

async fn images_generations_proxy(
    State(ctx): State<Arc<ProxyContext>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    media_proxy(ctx, headers, body, MediaKind::ImageGen).await
}

async fn images_edits_proxy(
    State(ctx): State<Arc<ProxyContext>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    media_proxy(ctx, headers, body, MediaKind::ImageEdit).await
}

async fn media_proxy(
    ctx: Arc<ProxyContext>,
    headers: HeaderMap,
    body: Bytes,
    kind: MediaKind,
) -> Response {
    if !check_auth(&headers, &ctx.local_bearer_token) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid local API token" })),
        )
            .into_response();
    }

    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/json")
        .to_string();

    // 1) Extract the incoming model name (list slug or alias).
    let boundary = if kind.model_in_multipart() {
        match media::parse_boundary(&content_type) {
            Some(b) => Some(b),
            None => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": "Missing multipart boundary in content-type" })),
                )
                    .into_response();
            }
        }
    } else {
        None
    };

    let incoming_model = if kind.model_in_multipart() {
        media::read_multipart_text_field(&body, boundary.as_deref().unwrap_or(""), "model")
    } else {
        serde_json::from_slice::<Value>(&body)
            .ok()
            .and_then(|v| v.get("model").and_then(|m| m.as_str()).map(String::from))
    };
    let Some(incoming_model) = incoming_model.filter(|m| !m.is_empty()) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "A 'model' field naming the routing list is required" })),
        )
            .into_response();
    };

    let started_at = Instant::now();
    let client_app_id = extract_app_id(&headers);
    let req_info = IncomingRequirements {
        needs_vision: false,
        needs_tools: false,
        estimated_tokens: (body.len() / 4) as i64,
        max_output_tokens: 0,
        is_embedding: true,
    };

    // 2) Resolve alias -> list, pick capability-compatible candidates.
    let (profile_slug, mut keyed_candidates, request_timeout_ms) = {
        let mut state = ctx.router_state.write().await;
        let resolved_slug = state
            .model_aliases
            .get(&incoming_model)
            .cloned()
            .unwrap_or_else(|| incoming_model.clone());
        let timeout_ms = state
            .profiles_by_slug
            .get(&resolved_slug)
            .map(|p| p.ttft_timeout_ms.clamp(3_000, 300_000))
            .unwrap_or(120_000);
        let cands = state.select_keyed_candidates(&resolved_slug, &req_info);
        (resolved_slug, cands, timeout_ms)
    };
    keyed_candidates.retain(|(item, _, _)| kind.item_supports(&item.capabilities));

    if keyed_candidates.is_empty() {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({
                "error": format!(
                    "No keys with the required capability in list '{}' (need: {})",
                    profile_slug,
                    match kind {
                        MediaKind::Transcription | MediaKind::Translation => "audio_in",
                        MediaKind::Speech => "audio_out",
                        MediaKind::ImageGen | MediaKind::ImageEdit => "image_gen",
                    }
                )
            })),
        )
            .into_response();
    }

    let mut last_upstream_error: Option<(u16, String)> = None;

    for (cand_idx, (item, key_cfg, provider)) in keyed_candidates.iter().enumerate() {
        let (res_tokens, res_cost) = RouterState::request_projection(key_cfg, &req_info);
        let Ok(api_key) = ctx.secrets.get_secret(&key_cfg.keychain_ref) else {
            last_upstream_error = Some((500, format!("تعذر قراءة سر المفتاح '{}'", key_cfg.key_name)));
            let mut state = ctx.router_state.write().await;
            state.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
            state.release_model_reservation(&key_cfg.id, &item.remote_model_id, res_tokens);
            continue;
        };

        // 3) Rebuild the per-candidate body with the remote model name.
        let upstream_body: Bytes = if let Some(b) = boundary.as_deref() {
            Bytes::from(media::replace_multipart_text_field(&body, b, "model", &item.remote_model_id).1)
        } else {
            match serde_json::from_slice::<Value>(&body) {
                Ok(mut v) => {
                    v["model"] = Value::String(item.remote_model_id.clone());
                    Bytes::from(serde_json::to_vec(&v).unwrap_or_else(|_| body.to_vec()))
                }
                Err(_) => body.clone(),
            }
        };

        let (base, resolved_token) = match crate::discovery::resolve_provider_credentials(
            &provider.base_url,
            &api_key,
        ) {
            Ok(pair) => pair,
            Err(msg) => {
                last_upstream_error = Some((400, msg));
                let mut state = ctx.router_state.write().await;
                state.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
                state.release_model_reservation(&key_cfg.id, &item.remote_model_id, res_tokens);
                continue;
            }
        };
        let url = format!("{base}{}", kind.path_suffix());

        let resp = ctx
            .http_client
            .post(&url)
            .timeout(std::time::Duration::from_millis(request_timeout_ms))
            .bearer_auth(&resolved_token)
            .header(header::CONTENT_TYPE, &content_type)
            .body(upstream_body)
            .send()
            .await;

        match resp {
            Ok(r) if r.status().is_success() => {
                let status_u16 = r.status().as_u16();
                let latency_ms = started_at.elapsed().as_millis() as i64;
                let upstream_ct = r
                    .headers()
                    .get(header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("application/json")
                    .to_string();

                // Settle this attempt + the never-tried remainder.
                {
                    let mut state = ctx.router_state.write().await;
                    for later in keyed_candidates.iter().skip(cand_idx) {
                        let (t, c) = RouterState::request_projection(&later.1, &req_info);
                        state.release_key_reservation(&later.1.id, t, c);
                        state.release_model_reservation(&later.1.id, &later.0.remote_model_id, t);
                    }
                }

                // Record usage (token counts are best-effort for media).
                let (rec, updated_key) = {
                    let mut state = ctx.router_state.write().await;
                    let r_usage = state.record_usage_and_cost(
                        &profile_slug,
                        client_app_id.clone(),
                        &key_cfg.id,
                        &item.remote_model_id,
                        req_info.estimated_tokens,
                        0,
                        latency_ms,
                        status_u16,
                        cand_idx > 0,
                        res_tokens,
                        res_cost,
                    );
                    (r_usage, state.api_keys.get(&key_cfg.id).cloned())
                };
                {
                    let pool_guard = ctx.db_pool.read().await;
                    if let Some(pool) = pool_guard.as_ref() {
                        if let Some(usage_rec) = rec {
                            let _ = db::record_usage_ledger(pool, &usage_rec).await;
                        }
                        if let Some(uk) = updated_key {
                            let _ = db::persist_key_usage_counters(pool, &uk).await;
                        }
                    }
                }

                let stream = r.bytes_stream().map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::Other, e)
                });
                return Response::builder()
                    .status(StatusCode::from_u16(status_u16).unwrap_or(StatusCode::OK))
                    .header(header::CONTENT_TYPE, upstream_ct)
                    .body(Body::from_stream(stream))
                    .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
            }
            Ok(r) => {
                let code = r.status().as_u16();
                let rl_hint = ratelimit::cooldown_from_headers(r.headers());
                let err_body = r.text().await.unwrap_or_default();
                last_upstream_error = Some((code, err_body.clone()));
                let updated_err_key = {
                    let mut state = ctx.router_state.write().await;
                    state.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
                    state.release_model_reservation(&key_cfg.id, &item.remote_model_id, res_tokens);
                    if code == 429 {
                        let hard = rl_hint
                            .map(|h| h.hard)
                            .unwrap_or_else(|| err_body.to_lowercase().contains("quota"));
                        if hard {
                            if let Some(h) = rl_hint {
                                state.mark_hard_exhausted_until(&key_cfg.id, h.seconds);
                            } else {
                                state.mark_hard_exhausted(&key_cfg.id);
                            }
                        } else {
                            state.mark_soft_cooldown(&key_cfg.id, rl_hint.map(|h| h.seconds).unwrap_or(60));
                        }
                    } else if code == 401 || code == 402 || code == 403 {
                        state.mark_error_disabled(&key_cfg.id);
                    } else if code >= 500 {
                        state.mark_soft_cooldown(&key_cfg.id, 45);
                    }
                    state.api_keys.get(&key_cfg.id).cloned()
                };
                if let Some(uk) = updated_err_key {
                    let pool_guard = ctx.db_pool.read().await;
                    if let Some(pool) = pool_guard.as_ref() {
                        let _ = db::persist_key_usage_counters(pool, &uk).await;
                    }
                }
                if (400..500).contains(&code) && code != 429 && code != 401 && code != 402 && code != 403 {
                    // A real client error (bad file, bad params): return as-is, no failover.
                    return (
                        StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST),
                        [(header::CONTENT_TYPE, "application/json")],
                        err_body,
                    )
                        .into_response();
                }
                continue;
            }
            Err(e) => {
                last_upstream_error = Some((504, format!("تعذر الوصول إلى {}: {}", provider.name, e)));
                let mut state = ctx.router_state.write().await;
                state.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
                state.release_model_reservation(&key_cfg.id, &item.remote_model_id, res_tokens);
                state.mark_soft_cooldown(&key_cfg.id, 30);
                continue;
            }
        }
    }

    // Settle any remaining reservations when the chain is exhausted.
    {
        let mut state = ctx.router_state.write().await;
        for later in keyed_candidates.iter() {
            let (t, c) = RouterState::request_projection(&later.1, &req_info);
            state.release_key_reservation(&later.1.id, t, c);
            state.release_model_reservation(&later.1.id, &later.0.remote_model_id, t);
        }
    }
    let (code, detail) = last_upstream_error
        .map(|(c, d)| (c, d))
        .unwrap_or((502, "جميع المرشحين فشلوا".to_string()));
    (
        StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_GATEWAY),
        Json(json!({ "error": { "message": detail, "type": "upstream_failover_exhausted", "profile": profile_slug } })),
    )
        .into_response()
}

#[allow(clippy::too_many_arguments)]
fn build_sse_stream_response_with_usage(
    resp: reqwest::Response,
    ctx: Arc<ProxyContext>,
    profile_slug: String,
    client_app_id: Option<String>,
    key_id: String,
    remote_model_id: String,
    fallback_prompt_tokens: i64,
    latency_ms: i64,
    status_u16: u16,
    failover_triggered: bool,
    res_tokens: i64,
    res_cost_usd: f64,
    converter: Option<crate::proxy::adapters::StreamConverter>,
) -> Response {
    use futures::StreamExt;

    let status = StatusCode::from_u16(status_u16).unwrap_or(StatusCode::OK);
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<bytes::Bytes, std::io::Error>>(32);

    tokio::spawn(async move {
        let mut upstream = resp.bytes_stream();
        let mut line_buf = String::new();
        let mut real_prompt: Option<i64> = None;
        let mut real_comp: Option<i64> = None;
        let mut streamed_chars: usize = 0;
        let mut conv = converter;

        while let Some(chunk_res) = upstream.next().await {
            match chunk_res {
                Ok(bytes) => {
                    if let Some(c) = conv.as_mut() {
                        // Converted protocol (Anthropic/Gemini): transform each
                        // upstream SSE event into OpenAI chunks.
                        if let Ok(text) = std::str::from_utf8(&bytes) {
                            line_buf.push_str(text);
                            while let Some(pos) = line_buf.find('\n') {
                                let line = line_buf[..pos].trim().to_string();
                                line_buf.drain(..=pos);
                                if let Some(data_str) = line.strip_prefix("data:") {
                                    let trimmed = data_str.trim();
                                    if !trimmed.is_empty() {
                                        for out_chunk in c.feed(trimmed) {
                                            scan_openai_chunk(
                                                &out_chunk,
                                                &mut real_prompt,
                                                &mut real_comp,
                                                &mut streamed_chars,
                                            );
                                            if tx
                                                .send(Ok(bytes::Bytes::from(format!(
                                                    "data: {out_chunk}\n\n"
                                                ))))
                                                .await
                                                .is_err()
                                            {
                                                return;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        // OpenAI passthrough: parse for usage, forward raw bytes.
                        if let Ok(text) = std::str::from_utf8(&bytes) {
                            line_buf.push_str(text);
                            while let Some(pos) = line_buf.find('\n') {
                                let line = line_buf[..pos].trim().to_string();
                                line_buf.drain(..=pos);
                                if let Some(data_str) = line.strip_prefix("data:") {
                                    let trimmed = data_str.trim();
                                    if trimmed != "[DONE]" && !trimmed.is_empty() {
                                        scan_openai_chunk(
                                            trimmed,
                                            &mut real_prompt,
                                            &mut real_comp,
                                            &mut streamed_chars,
                                        );
                                    }
                                }
                            }
                        }
                        if tx.send(Ok(bytes)).await.is_err() {
                            break;
                        }
                    }
                }
                Err(e) => {
                    let _ = tx.send(Err(std::io::Error::new(std::io::ErrorKind::Other, e))).await;
                    break;
                }
            }
        }

        // Converted streams close with a usage chunk + [DONE].
        if let Some(c) = conv.as_mut() {
            for out_chunk in c.finalize() {
                scan_openai_chunk(
                    &out_chunk,
                    &mut real_prompt,
                    &mut real_comp,
                    &mut streamed_chars,
                );
                let payload = format!("data: {out_chunk}\n\n");
                if tx.send(Ok(bytes::Bytes::from(payload))).await.is_err() {
                    break;
                }
            }
            if let Some(p) = c.prompt_tokens {
                real_prompt = Some(p);
            }
            if let Some(cmp) = c.completion_tokens {
                real_comp = Some(cmp);
            }
        }

        let prompt_tok = real_prompt.unwrap_or(fallback_prompt_tokens);
        let comp_tok = real_comp.unwrap_or_else(|| ((streamed_chars as f64 / 3.5).ceil() as i64).max(1));

        let (rec, updated_key) = {
            let mut state = ctx.router_state.write().await;
            let r_usage = state.record_usage_and_cost(
                &profile_slug,
                client_app_id,
                &key_id,
                &remote_model_id,
                prompt_tok,
                comp_tok,
                latency_ms,
                status_u16,
                failover_triggered,
                res_tokens,
                res_cost_usd,
            );
            (r_usage, state.api_keys.get(&key_id).cloned())
        };
        let pool_guard = ctx.db_pool.read().await;
        if let Some(pool) = pool_guard.as_ref() {
            if let Some(usage_rec) = rec {
                let _ = db::record_usage_ledger(pool, &usage_rec).await;
            }
            if let Some(uk) = updated_key {
                let _ = db::persist_key_usage_counters(pool, &uk).await;
            }
        }
    });

    let out_stream = futures::stream::unfold(rx, |mut r| async move {
        r.recv().await.map(|item| (item, r))
    });
    let body = Body::from_stream(out_stream);

    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-cache")
        .header(header::CONNECTION, "keep-alive")
        .header("x-accel-buffering", "no")
        .body(body)
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// Extract usage numbers and streamed char counts from an OpenAI-format chunk.
fn scan_openai_chunk(
    chunk: &str,
    real_prompt: &mut Option<i64>,
    real_comp: &mut Option<i64>,
    streamed_chars: &mut usize,
) {
    let Ok(v) = serde_json::from_str::<Value>(chunk) else {
        return;
    };
    if let Some(u) = v.get("usage") {
        if let Some(p) = u.get("prompt_tokens").and_then(|x| x.as_i64()) {
            *real_prompt = Some(p);
        }
        if let Some(c) = u.get("completion_tokens").and_then(|x| x.as_i64()) {
            *real_comp = Some(c);
        }
    }
    if let Some(delta_txt) = v
        .pointer("/choices/0/delta/content")
        .and_then(|x| x.as_str())
    {
        *streamed_chars += delta_txt.chars().count();
    }
}

fn extract_app_id(headers: &HeaderMap) -> Option<String> {
    if let Some(v) = headers.get("x-app-id").and_then(|v| v.to_str().ok()) {
        let s = v.trim();
        if !s.is_empty() {
            return Some(s.to_string());
        }
    }
    if let Some(v) = headers.get("x-title").and_then(|v| v.to_str().ok()) {
        let s = v.trim();
        if !s.is_empty() {
            return Some(s.to_string());
        }
    }
    if let Some(ua) = headers.get("user-agent").and_then(|v| v.to_str().ok()) {
        let low = ua.to_lowercase();
        for (needle, name) in [
            ("cursor", "Cursor"),
            ("opencode", "OpenCode"),
            ("claude", "Claude Code"),
            ("continue", "Continue"),
            ("cline", "Cline"),
            ("open-webui", "Open WebUI"),
            ("cherry", "Cherry Studio"),
            ("python", "Python SDK"),
            ("node", "Node.js"),
            ("curl", "cURL"),
        ] {
            if low.contains(needle) {
                return Some(name.to_string());
            }
        }
        let first = ua.split('/').next().unwrap_or("").trim();
        if !first.is_empty() {
            return Some(first.chars().take(40).collect());
        }
    }
    None
}

async fn chat_completions_proxy(
    State(ctx): State<Arc<ProxyContext>>,
    headers: HeaderMap,
    Json(mut payload): Json<Value>,
) -> Response {
    if !check_auth(&headers, &ctx.local_bearer_token) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid local API token" })),
        )
            .into_response();
    }

    let profile_slug = payload
        .get("model")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let is_stream = payload
        .get("stream")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let payload_str = payload.to_string();
    let req_info = IncomingRequirements {
        needs_vision: payload_str.contains("image_url") || payload_str.contains(r#""type":"image""#),
        needs_tools: payload.get("tools").is_some() || payload.get("functions").is_some(),
        estimated_tokens: RouterState::estimate_prompt_tokens(&payload_str, 0),
        // Some providers (e.g. Cerebras) use max_completion_tokens instead of
        // max_tokens; read both so the guard's output projection is realistic.
        max_output_tokens: payload
            .get("max_tokens")
            .or_else(|| payload.get("max_completion_tokens"))
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        is_embedding: false,
    };

    let started_at = Instant::now();
    let client_app_id = extract_app_id(&headers);

    // Primary V2 Multi-Key Routing Path (supports duplicate models across multiple keys & $0.00 Guard)
    let (profile_slug, keyed_candidates, request_timeout_ms) = {
        let mut state = ctx.router_state.write().await;
        // Resolve model aliases: an alias routes through its target list.
        let resolved_slug = state
            .model_aliases
            .get(&profile_slug)
            .cloned()
            .unwrap_or_else(|| profile_slug.clone());
        let timeout_ms = state
            .profiles_by_slug
            .get(&resolved_slug)
            .map(|p| p.ttft_timeout_ms.clamp(3_000, 120_000))
            .unwrap_or(15_000);
        let cands = state.select_keyed_candidates(&resolved_slug, &req_info);
        (resolved_slug, cands, timeout_ms)
    };

    let mut last_upstream_error: Option<(u16, String)> = None;

    if !keyed_candidates.is_empty() {
        let mut failover_triggered = false;
        for (cand_idx, (item, key_cfg, provider)) in keyed_candidates.iter().enumerate() {
            // Reservation amounts claimed by select_keyed_candidates for this key.
            let (res_tokens, res_cost) = RouterState::request_projection(key_cfg, &req_info);
            let has_model_limits = key_cfg
                .model_limits
                .contains_key(&item.remote_model_id);
            let Ok(api_key) = ctx.secrets.get_secret(&key_cfg.keychain_ref) else {
                last_upstream_error = Some((500, format!("تعذر قراءة سر المفتاح '{}' من خزنة النظام", key_cfg.key_name)));
                failover_triggered = true;
                {
                    let mut state = ctx.router_state.write().await;
                    state.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
                    state.release_model_reservation(&key_cfg.id, &item.remote_model_id, res_tokens);
                }
                continue;
            };

            payload["model"] = Value::String(item.remote_model_id.clone());
            if is_stream && payload.get("stream_options").is_none() {
                payload["stream_options"] = json!({ "include_usage": true });
            }
            let protocol = crate::proxy::adapters::parse_protocol(&provider.protocol);
            let (base, resolved_token) = match crate::discovery::resolve_provider_credentials(
                &provider.base_url,
                &api_key,
            ) {
                Ok(pair) => pair,
                Err(msg) => {
                    last_upstream_error = Some((400, msg));
                    failover_triggered = true;
                    {
                        let mut state = ctx.router_state.write().await;
                        state.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
                        state.release_model_reservation(&key_cfg.id, &item.remote_model_id, res_tokens);
                    }
                    continue;
                }
            };
            let url = format!(
                "{}{}",
                base.trim_end_matches('/'),
                protocol.chat_path(&item.remote_model_id, is_stream)
            );
            let upstream_body = protocol.build_request(&payload, &item.remote_model_id);

            let mut req = ctx
                .http_client
                .post(&url)
                .timeout(std::time::Duration::from_millis(request_timeout_ms));
            req = match protocol {
                crate::proxy::adapters::Protocol::OpenAi => req.bearer_auth(&resolved_token),
                _ => {
                    for (h, v) in protocol.auth_headers(&resolved_token) {
                        req = req.header(h, v);
                    }
                    req
                }
            };
            let resp = req.json(&upstream_body).send().await;

            match resp {
                Ok(r) if r.status().is_success() => {
                    let status_u16 = r.status().as_u16();
                    let latency_ms = started_at.elapsed().as_millis() as i64;

                    if is_stream {
                        // Settle the in-flight reservations of the candidates that
                        // were never tried (failover chain below this one).
                        {
                            let mut state = ctx.router_state.write().await;
                            for later in keyed_candidates.iter().skip(cand_idx + 1) {
                                let (t, c) = RouterState::request_projection(&later.1, &req_info);
                                state.release_key_reservation(&later.1.id, t, c);
                                state.release_model_reservation(&later.1.id, &later.0.remote_model_id, t);
                            }
                        }
                        return build_sse_stream_response_with_usage(
                            r,
                            ctx.clone(),
                            profile_slug.clone(),
                            client_app_id.clone(),
                            key_cfg.id.clone(),
                            item.remote_model_id.clone(),
                            req_info.estimated_tokens,
                            latency_ms,
                            status_u16,
                            failover_triggered,
                            res_tokens,
                            res_cost,
                            if protocol.needs_conversion() {
                                Some(crate::proxy::adapters::StreamConverter::new(
                                    protocol,
                                    &item.remote_model_id,
                                ))
                            } else {
                                None
                            },
                        );
                    }

                    let raw_body = r.text().await.unwrap_or_default();
                    let body = match protocol.convert_response(&raw_body, &item.remote_model_id) {
                        Ok(b) => b,
                        Err(_) => raw_body.clone(),
                    };
                    let (prompt_tok, comp_tok) = extract_usage_tokens(&body, req_info.estimated_tokens);
                    let (rec, updated_key) = {
                        let mut state = ctx.router_state.write().await;
                        let r_usage = state.record_usage_and_cost(
                            &profile_slug,
                            client_app_id.clone(),
                            &key_cfg.id,
                            &item.remote_model_id,
                            prompt_tok,
                            comp_tok,
                            latency_ms,
                            status_u16,
                            failover_triggered,
                            res_tokens,
                            res_cost,
                        );
                        for later in keyed_candidates.iter().skip(cand_idx + 1) {
                            let (t, c) = RouterState::request_projection(&later.1, &req_info);
                            state.release_key_reservation(&later.1.id, t, c);
                            state.release_model_reservation(&later.1.id, &later.0.remote_model_id, t);
                        }
                        (r_usage, state.api_keys.get(&key_cfg.id).cloned())
                    };
                    let pool_guard = ctx.db_pool.read().await;
                    if let Some(pool) = pool_guard.as_ref() {
                        if let Some(usage_rec) = rec {
                            let _ = db::record_usage_ledger(pool, &usage_rec).await;
                        }
                        if let Some(uk) = updated_key {
                            let _ = db::persist_key_usage_counters(pool, &uk).await;
                        }
                    }
                    return (
                        StatusCode::from_u16(status_u16).unwrap_or(StatusCode::OK),
                        [("content-type", "application/json")],
                        body,
                    )
                        .into_response();
                }
                Ok(r) => {
                    let code = r.status().as_u16();
                    // Read the provider's rate-limit hints before the body consumes the response.
                    let rl_hint = ratelimit::cooldown_from_headers(r.headers());
                    let err_body = r.text().await.unwrap_or_default();
                    let err_low = err_body.to_lowercase();
                    last_upstream_error = Some((code, err_body.clone()));
                    failover_triggered = true;

                    let updated_err_key = {
                        let mut state = ctx.router_state.write().await;
                        // This attempt failed: settle its in-flight reservation.
                        state.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
                        state.release_model_reservation(&key_cfg.id, &item.remote_model_id, res_tokens);
                        if code == 429 {
                            // Prefer the provider's own reset hint over the body-text heuristic.
                            let hard = rl_hint
                                .map(|h| h.hard)
                                .unwrap_or_else(|| {
                                    err_low.contains("day") || err_low.contains("quota") || err_low.contains("rpd")
                                });
                            // When the user defined per-model limits, a 429 almost
                            // always exhausts that specific model's quota (e.g.
                            // one Gemini model's daily quota), not the whole key:
                            // cool the model only so failover can reuse this key
                            // with its other models. (Must run before the key
                            // borrow below to keep the borrow checker happy.)
                            if has_model_limits {
                                state.set_model_cooldown(
                                    &key_cfg.id,
                                    &item.remote_model_id,
                                    if hard { BucketStatus::HardExhausted } else { BucketStatus::SoftCooldown },
                                    if hard {
                                        rl_hint.map(|h| h.seconds)
                                    } else {
                                        Some(rl_hint.map(|h| h.seconds).unwrap_or(60))
                                    },
                                );
                            }
                        }
                        if let Some(k) = state.api_keys.get_mut(&key_cfg.id) {
                            if code == 429 {
                                let hard = rl_hint
                                    .map(|h| h.hard)
                                    .unwrap_or_else(|| {
                                        err_low.contains("day") || err_low.contains("quota") || err_low.contains("rpd")
                                    });
                                if has_model_limits {
                                    // The model was cooled above; the key itself stays available.
                                    Some(k.clone())
                                } else if hard {
                                    k.status = BucketStatus::HardExhausted;
                                    k.cooldown_until_utc = Some(
                                        (Utc::now() + Duration::seconds(
                                            rl_hint.map(|h| h.seconds).unwrap_or(12 * 3600),
                                        )).to_rfc3339(),
                                    );
                                    Some(k.clone())
                                } else {
                                    k.status = BucketStatus::SoftCooldown;
                                    k.cooldown_until_utc = Some(
                                        (Utc::now() + Duration::seconds(
                                            rl_hint.map(|h| h.seconds).unwrap_or(60),
                                        )).to_rfc3339(),
                                    );
                                    Some(k.clone())
                                }
                            } else if code == 401 || code == 402 || code == 403 {
                                k.status = BucketStatus::ErrorDisabled;
                                Some(k.clone())
                            } else if code >= 500 {
                                k.status = BucketStatus::SoftCooldown;
                                k.cooldown_until_utc = Some((Utc::now() + Duration::seconds(45)).to_rfc3339());
                                Some(k.clone())
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    };
                    if let Some(uk) = updated_err_key {
                        let pool_guard = ctx.db_pool.read().await;
                        if let Some(pool) = pool_guard.as_ref() {
                            let _ = db::persist_key_usage_counters(pool, &uk).await;
                        }
                        continue;
                    }

                    // 400 client error: return directly without penalizing the key.
                    // Settle this attempt's reservation plus the untried candidates'.
                    {
                        let mut state = ctx.router_state.write().await;
                        state.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
                        state.release_model_reservation(&key_cfg.id, &item.remote_model_id, res_tokens);
                        for later in keyed_candidates.iter().skip(cand_idx + 1) {
                            let (t, c) = RouterState::request_projection(&later.1, &req_info);
                            state.release_key_reservation(&later.1.id, t, c);
                            state.release_model_reservation(&later.1.id, &later.0.remote_model_id, t);
                        }
                    }
                    return (
                        StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST),
                        [("content-type", "application/json")],
                        err_body,
                    )
                        .into_response();
                }
                Err(e) => {
                    last_upstream_error = Some((504, format!("انتهت مهلة الاتصال أو تعذر الوصول إلى {}: {}", provider.name, e)));
                    failover_triggered = true;
                    let mut state = ctx.router_state.write().await;
                    state.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
                    state.release_model_reservation(&key_cfg.id, &item.remote_model_id, res_tokens);
                    if let Some(k) = state.api_keys.get_mut(&key_cfg.id) {
                        k.status = BucketStatus::SoftCooldown;
                        k.cooldown_until_utc = Some((Utc::now() + Duration::seconds(30)).to_rfc3339());
                    }
                    continue;
                }
            }
        }
    }

    // Legacy Stage 1 fallback path
    let candidates = {
        let mut state = ctx.router_state.write().await;
        state.select_candidates(&profile_slug, &req_info)
    };

    if candidates.is_empty() {
        if let Some((code, detail)) = last_upstream_error {
            return (
                StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_GATEWAY),
                Json(json!({
                    "error": {
                        "message": detail,
                        "type": "upstream_failover_exhausted",
                        "profile": profile_slug
                    }
                })),
            )
                .into_response();
        }
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": format!("No healthy/compatible models available in profile '{}'", profile_slug) })),
        )
            .into_response();
    }

    for (model, account) in candidates {
        let Ok(api_key) = ctx.secrets.get_secret(&account.keychain_ref) else {
            continue;
        };

        payload["model"] = Value::String(model.remote_model_id.clone());
        let endpoint = format!("{}/chat/completions", account.base_url.trim_end_matches('/'));

        let resp = ctx
            .http_client
            .post(&endpoint)
            .bearer_auth(&api_key)
            .json(&payload)
            .send()
            .await;

        match resp {
            Ok(r) if r.status().is_success() => {
                if is_stream {
                    let st = StatusCode::from_u16(r.status().as_u16()).unwrap_or(StatusCode::OK);
                    let byte_stream = r.bytes_stream().map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e));
                    return Response::builder()
                        .status(st)
                        .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
                        .header(header::CACHE_CONTROL, "no-cache")
                        .body(Body::from_stream(byte_stream))
                        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
                }
                let status = r.status();
                let body = r.text().await.unwrap_or_default();
                return (
                    StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::OK),
                    [("content-type", "application/json")],
                    body,
                )
                    .into_response();
            }
            Ok(r) => {
                let code = r.status().as_u16();
                let rl_hint = ratelimit::cooldown_from_headers(r.headers());
                let err_body = r.text().await.unwrap_or_default().to_lowercase();
                let mut state = ctx.router_state.write().await;
                if code == 429 {
                    let hard = rl_hint
                        .map(|h| h.hard)
                        .unwrap_or_else(|| {
                            err_body.contains("day") || err_body.contains("quota") || err_body.contains("rpd")
                        });
                    if hard {
                        if let Some(h) = rl_hint {
                            state.mark_hard_exhausted_until(&model.bucket_id, h.seconds);
                        } else {
                            state.mark_hard_exhausted(&model.bucket_id);
                        }
                    } else {
                        state.mark_soft_cooldown(&model.bucket_id, rl_hint.map(|h| h.seconds).unwrap_or(60));
                    }
                    continue;
                } else if code == 401 || code == 402 || code == 403 {
                    state.mark_error_disabled(&model.bucket_id);
                    continue;
                } else if code >= 500 {
                    state.mark_soft_cooldown(&model.bucket_id, 45);
                    continue;
                } else {
                    return (
                        StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST),
                        [("content-type", "application/json")],
                        err_body,
                    )
                        .into_response();
                }
            }
            Err(_) => {
                let mut state = ctx.router_state.write().await;
                state.mark_soft_cooldown(&model.bucket_id, 30);
                continue;
            }
        }
    }

    if let Some((code, detail)) = last_upstream_error {
        return (
            StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_GATEWAY),
            Json(json!({
                "error": {
                    "message": detail,
                    "type": "upstream_failover_exhausted",
                    "profile": profile_slug
                }
            })),
        )
            .into_response();
    }

    (
        StatusCode::BAD_GATEWAY,
        Json(json!({ "error": "All candidate models in profile failed or hit quota limits" })),
    )
        .into_response()
}


async fn embeddings_proxy(
    State(ctx): State<Arc<ProxyContext>>,
    headers: HeaderMap,
    Json(mut payload): Json<Value>,
) -> Response {
    if !check_auth(&headers, &ctx.local_bearer_token) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid local proxy bearer token" })),
        )
            .into_response();
    }

    let profile_slug = payload
        .get("model")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let payload_str = payload.to_string();
    let req_info = IncomingRequirements {
        needs_vision: false,
        needs_tools: false,
        estimated_tokens: RouterState::estimate_prompt_tokens(&payload_str, 0),
        max_output_tokens: 0,
        is_embedding: true,
    };
    let started_at = Instant::now();
    let client_app_id = extract_app_id(&headers);

    let (profile_slug, keyed_candidates, request_timeout_ms) = {
        let mut state = ctx.router_state.write().await;
        let resolved_slug = state
            .model_aliases
            .get(&profile_slug)
            .cloned()
            .unwrap_or_else(|| profile_slug.clone());
        let timeout_ms = state
            .profiles_by_slug
            .get(&resolved_slug)
            .map(|p| p.ttft_timeout_ms.clamp(3_000, 120_000))
            .unwrap_or(15_000);
        let cands = state.select_keyed_candidates(&resolved_slug, &req_info);
        (resolved_slug, cands, timeout_ms)
    };

    let mut last_error: Option<(u16, String)> = None;
    let mut failover_triggered = false;

    for (cand_idx, (item, key_cfg, provider)) in keyed_candidates.iter().enumerate() {
        // Reservation amounts claimed by select_keyed_candidates for this key.
        let (res_tokens, res_cost) = RouterState::request_projection(key_cfg, &req_info);
        let Ok(api_key) = ctx.secrets.get_secret(&key_cfg.keychain_ref) else {
            failover_triggered = true;
            ctx.router_state.write().await.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
            continue;
        };
        let (chat_ep, resolved_token) = match resolve_provider_endpoint_and_key(&provider.base_url, &api_key) {
            Ok(pair) => pair,
            Err(msg) => {
                last_error = Some((400, msg));
                failover_triggered = true;
                ctx.router_state.write().await.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
                continue;
            }
        };
        let endpoint = chat_ep.replace("/chat/completions", "/embeddings");
        payload["model"] = Value::String(item.remote_model_id.clone());

        match ctx
            .http_client
            .post(&endpoint)
            .timeout(std::time::Duration::from_millis(request_timeout_ms))
            .bearer_auth(&resolved_token)
            .json(&payload)
            .send()
            .await
        {
            Ok(r) if r.status().is_success() => {
                let status_u16 = r.status().as_u16();
                let latency_ms = started_at.elapsed().as_millis() as i64;
                let body = r.text().await.unwrap_or_default();
                let (prompt_tok, comp_tok) = extract_usage_tokens(&body, req_info.estimated_tokens);
                let (rec, updated_key) = {
                    let mut state = ctx.router_state.write().await;
                    let r_usage = state.record_usage_and_cost(
                        &profile_slug,
                        client_app_id.clone(),
                        &key_cfg.id,
                        &item.remote_model_id,
                        prompt_tok,
                        comp_tok,
                        latency_ms,
                        status_u16,
                        failover_triggered,
                        res_tokens,
                        res_cost,
                    );
                    for later in keyed_candidates.iter().skip(cand_idx + 1) {
                        let (t, c) = RouterState::request_projection(&later.1, &req_info);
                        state.release_key_reservation(&later.1.id, t, c);
                        state.release_model_reservation(&later.1.id, &later.0.remote_model_id, t);
                    }
                    (r_usage, state.api_keys.get(&key_cfg.id).cloned())
                };
                let pool_guard = ctx.db_pool.read().await;
                if let Some(pool) = pool_guard.as_ref() {
                    if let Some(usage_rec) = rec {
                        let _ = db::record_usage_ledger(pool, &usage_rec).await;
                    }
                    if let Some(uk) = updated_key {
                        let _ = db::persist_key_usage_counters(pool, &uk).await;
                    }
                }
                return (
                    StatusCode::from_u16(status_u16).unwrap_or(StatusCode::OK),
                    [("content-type", "application/json")],
                    body,
                )
                    .into_response();
            }
            Ok(r) => {
                let code = r.status().as_u16();
                let body = r.text().await.unwrap_or_default();
                last_error = Some((code, body));
                failover_triggered = true;
                {
                    let mut state = ctx.router_state.write().await;
                    state.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
                    state.release_model_reservation(&key_cfg.id, &item.remote_model_id, res_tokens);
                }
            }
            Err(e) => {
                last_error = Some((504, format!("تعذر الاتصال بمزوّد التضمين {}: {}", provider.name, e)));
                failover_triggered = true;
                {
                    let mut state = ctx.router_state.write().await;
                    state.release_key_reservation(&key_cfg.id, res_tokens, res_cost);
                    state.release_model_reservation(&key_cfg.id, &item.remote_model_id, res_tokens);
                }
            }
        }
    }

    if let Some((code, detail)) = last_error {
        return (
            StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_GATEWAY),
            Json(json!({ "error": { "message": detail, "profile": profile_slug } })),
        )
            .into_response();
    }
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({ "error": format!("No healthy embedding models available in profile '{}'", profile_slug) })),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_cloudflare_account_id_and_rejects_missing_id() {
        let base = "https://api.cloudflare.com/client/v4/accounts/{ID}/ai/v1";
        let (ep, tok) = resolve_provider_endpoint_and_key(base, "acct12345:cf_secret_tok").unwrap();
        assert_eq!(ep, "https://api.cloudflare.com/client/v4/accounts/acct12345/ai/v1/chat/completions");
        assert_eq!(tok, "cf_secret_tok");

        let err = resolve_provider_endpoint_and_key(base, "only_token_without_account_id");
        assert!(err.is_err());
    }
}
