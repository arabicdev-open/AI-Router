//! Native upstream protocol adapters.
//!
//! Connected apps always speak the OpenAI-compatible wire format to the
//! proxy. When the target provider speaks something else, we convert here:
//! request bodies before sending, response bodies and SSE streams on the
//! way back. Supported upstream protocols: Anthropic Messages API and
//! Google Gemini generateContent (plus passthrough OpenAI).

use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    OpenAi,
    Anthropic,
    Gemini,
}

pub fn parse_protocol(s: &str) -> Protocol {
    match s.trim().to_lowercase().as_str() {
        "anthropic" => Protocol::Anthropic,
        "gemini" => Protocol::Gemini,
        _ => Protocol::OpenAi,
    }
}

impl Protocol {
    /// Upstream chat path appended to the provider base URL.
    pub fn chat_path(self, remote_model: &str, stream: bool) -> String {
        match self {
            Protocol::OpenAi => "/chat/completions".into(),
            Protocol::Anthropic => "/v1/messages".into(),
            Protocol::Gemini => {
                if stream {
                    format!("/v1beta/models/{remote_model}:streamGenerateContent?alt=sse")
                } else {
                    format!("/v1beta/models/{remote_model}:generateContent")
                }
            }
        }
    }

    /// Extra auth headers (empty for OpenAI: the caller uses bearer_auth).
    pub fn auth_headers(self, token: &str) -> Vec<(&'static str, String)> {
        match self {
            Protocol::OpenAi => vec![],
            Protocol::Anthropic => vec![
                ("x-api-key", token.to_string()),
                ("anthropic-version", "2023-06-01".to_string()),
            ],
            Protocol::Gemini => vec![("x-goog-api-key", token.to_string())],
        }
    }

    /// Convert an OpenAI chat payload into the native request body.
    /// `payload` already has the remote model name set; it is only read.
    pub fn build_request(self, payload: &Value, remote_model: &str) -> Value {
        match self {
            Protocol::OpenAi => payload.clone(),
            Protocol::Anthropic => anthropic::build_request(payload, remote_model),
            Protocol::Gemini => gemini::build_request(payload, remote_model),
        }
    }

    /// Convert a native non-streaming response body to OpenAI chat.completion
    /// JSON. OpenAI bodies pass through untouched.
    pub fn convert_response(self, body: &str, remote_model: &str) -> Result<String, String> {
        match self {
            Protocol::OpenAi => Ok(body.to_string()),
            Protocol::Anthropic => {
                let v: Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
                Ok(anthropic::response_to_openai(&v, remote_model).to_string())
            }
            Protocol::Gemini => {
                let v: Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
                Ok(gemini::response_to_openai(&v, remote_model).to_string())
            }
        }
    }

    pub fn needs_conversion(self) -> bool {
        !matches!(self, Protocol::OpenAi)
    }
}

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

/// Split an OpenAI `messages` array into (system_text, chat_messages).
/// A top-level `system` field (some clients send it) is merged in.
fn split_system(messages: &Value) -> (String, Vec<&Value>) {
    let mut system = String::new();
    let mut rest = Vec::new();
    if let Some(arr) = messages.as_array() {
        for m in arr {
            let role = m.get("role").and_then(|r| r.as_str()).unwrap_or("user");
            if role == "system" || role == "developer" {
                let t = match m.get("content") {
                    Some(Value::String(s)) => s.clone(),
                    Some(Value::Array(parts)) => parts
                        .iter()
                        .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
                        .collect::<Vec<_>>()
                        .join("\n"),
                    _ => String::new(),
                };
                if !system.is_empty() {
                    system.push('\n');
                }
                system.push_str(&t);
            } else {
                rest.push(m);
            }
        }
    }
    (system, rest)
}

/// Merge a top-level `system` string (or array) with the message-level system.
fn collect_system(payload: &Value) -> String {
    let (mut system, _) = split_system(&payload["messages"]);
    if let Some(top) = payload.get("system") {
        let extra = match top {
            Value::String(s) => s.clone(),
            Value::Array(parts) => parts
                .iter()
                .filter_map(|p| match p {
                    Value::String(s) => Some(s.clone()),
                    v => v.get("text").and_then(|t| t.as_str()).map(String::from),
                })
                .collect::<Vec<_>>()
                .join("\n"),
            _ => String::new(),
        };
        if !extra.is_empty() {
            if !system.is_empty() {
                system.push('\n');
            }
            system.push_str(&extra);
        }
    }
    system
}

/// Extract the text of a message's content (string or parts array).
fn content_text(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

fn openai_max_tokens(payload: &Value) -> i64 {
    payload
        .get("max_tokens")
        .or_else(|| payload.get("max_completion_tokens"))
        .and_then(|v| v.as_i64())
        .unwrap_or(4096)
}

fn map_tool_choice_openai_to_anthropic(tc: &Value) -> Value {
    match tc {
        Value::String(s) => match s.as_str() {
            "required" => json!({ "type": "any" }),
            "none" => json!({ "type": "none" }),
            _ => json!({ "type": "auto" }),
        },
        v => {
            let name = v.pointer("/function/name").and_then(|n| n.as_str()).unwrap_or("");
            json!({ "type": "tool", "name": name })
        }
    }
}

// ---------------------------------------------------------------------------
// Anthropic Messages API
// ---------------------------------------------------------------------------

pub mod anthropic {
    use super::*;

    pub fn build_request(payload: &Value, remote_model: &str) -> Value {
        let (system, messages) = split_system(&payload["messages"]);
        let system = if system.is_empty() { collect_system(payload) } else { system };
        let mut out = json!({
            "model": remote_model,
            "max_tokens": openai_max_tokens(payload),
            "messages": [],
        });
        if !system.is_empty() {
            out["system"] = Value::String(system);
        }
        if let Some(t) = payload.get("temperature") {
            out["temperature"] = t.clone();
        }
        if let Some(t) = payload.get("top_p") {
            out["top_p"] = t.clone();
        }
        if let Some(s) = payload.get("stop").and_then(|s| s.as_array()) {
            out["stop_sequences"] = json!(s);
        }
        if let Some(true) = payload.get("stream").and_then(|s| s.as_bool()) {
            out["stream"] = json!(true);
        }

        let mut converted = Vec::new();
        for m in messages {
            let role = m.get("role").and_then(|r| r.as_str()).unwrap_or("user");
            let mut blocks: Vec<Value> = Vec::new();

            match m.get("content") {
                Some(Value::String(s)) => {
                    blocks.push(json!({ "type": "text", "text": s }));
                }
                Some(Value::Array(parts)) => {
                    for p in parts {
                        match p.get("type").and_then(|t| t.as_str()).unwrap_or("text") {
                            "text" => {
                                blocks.push(json!({ "type": "text", "text": p["text"] }));
                            }
                            "image_url" => {
                                if let Some(url) =
                                    p.pointer("/image_url/url").and_then(|u| u.as_str())
                                {
                                    if let Some((media, data)) = data_url_parts(url) {
                                        blocks.push(json!({
                                            "type": "image",
                                            "source": { "type": "base64", "media_type": media, "data": data }
                                        }));
                                    } else {
                                        blocks.push(json!({
                                            "type": "image",
                                            "source": { "type": "url", "url": url }
                                        }));
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }

            // Assistant tool_calls -> tool_use blocks.
            if let Some(calls) = m.get("tool_calls").and_then(|c| c.as_array()) {
                for c in calls {
                    let name = c.pointer("/function/name").cloned().unwrap_or(Value::Null);
                    let args = c
                        .pointer("/function/arguments")
                        .and_then(|a| a.as_str())
                        .and_then(|s| serde_json::from_str::<Value>(s).ok())
                        .unwrap_or(json!({}));
                    blocks.push(json!({
                        "type": "tool_use",
                        "id": c.get("id").cloned().unwrap_or(Value::Null),
                        "name": name,
                        "input": args,
                    }));
                }
            }
            // Tool results come back as a user turn with tool_result blocks.
            if role == "tool" {
                let tool_use_id = m.get("tool_call_id").cloned().unwrap_or(Value::Null);
                let text = m.get("content").map(content_text).unwrap_or_default();
                converted.push(json!({
                    "role": "user",
                    "content": [ { "type": "tool_result", "tool_use_id": tool_use_id, "content": text } ]
                }));
                continue;
            }

            if !blocks.is_empty() {
                converted.push(json!({
                    "role": if role == "assistant" { "assistant" } else { "user" },
                    "content": blocks,
                }));
            }
        }
        out["messages"] = Value::Array(converted);

        if let Some(tools) = payload.get("tools").and_then(|t| t.as_array()) {
            let defs: Vec<Value> = tools
                .iter()
                .filter_map(|t| {
                    let f = t.get("function")?;
                    Some(json!({
                        "name": f.get("name"),
                        "description": f.get("description"),
                        "input_schema": f.get("parameters"),
                    }))
                })
                .collect();
            if !defs.is_empty() {
                out["tools"] = Value::Array(defs);
            }
        }
        if let Some(tc) = payload.get("tool_choice") {
            out["tool_choice"] = map_tool_choice_openai_to_anthropic(tc);
        }
        out
    }

    pub fn response_to_openai(v: &Value, remote_model: &str) -> Value {
        let mut content = String::new();
        let mut tool_calls = Vec::new();
        if let Some(blocks) = v.get("content").and_then(|c| c.as_array()) {
            for b in blocks {
                match b.get("type").and_then(|t| t.as_str()).unwrap_or("text") {
                    "text" => content.push_str(b.get("text").and_then(|t| t.as_str()).unwrap_or("")),
                    "tool_use" => tool_calls.push(json!({
                        "id": b.get("id").cloned().unwrap_or(json!("tool_0")),
                        "type": "function",
                        "function": {
                            "name": b.get("name").cloned().unwrap_or(Value::Null),
                            "arguments": b.get("input").cloned().unwrap_or(json!({})).to_string(),
                        }
                    })),
                    _ => {}
                }
            }
        }
        let stop_reason = v.get("stop_reason").and_then(|s| s.as_str()).unwrap_or("end_turn");
        let finish = match stop_reason {
            "max_tokens" => "length",
            "tool_use" => "tool_calls",
            _ => "stop",
        };
        let prompt = v.pointer("/usage/input_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
        let comp = v.pointer("/usage/output_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
        let mut message = json!({ "role": "assistant", "content": if content.is_empty() { Value::Null } else { Value::String(content) } });
        if !tool_calls.is_empty() {
            message["tool_calls"] = Value::Array(tool_calls);
        }
        json!({
            "id": v.get("id").cloned().unwrap_or(json!("chatcmpl-anthropic")),
            "object": "chat.completion",
            "created": 0,
            "model": remote_model,
            "choices": [ { "index": 0, "message": message, "finish_reason": finish } ],
            "usage": { "prompt_tokens": prompt, "completion_tokens": comp, "total_tokens": prompt + comp }
        })
    }
}

// ---------------------------------------------------------------------------
// Google Gemini generateContent
// ---------------------------------------------------------------------------

pub mod gemini {
    use super::*;

    pub fn build_request(payload: &Value, _remote_model: &str) -> Value {
        let (system, messages) = split_system(&payload["messages"]);
        let system = if system.is_empty() { collect_system(payload) } else { system };
        let mut out = json!({});
        if !system.is_empty() {
            out["systemInstruction"] = json!({ "parts": [ { "text": system } ] });
        }

        let mut contents = Vec::new();
        for m in messages {
            let role = m.get("role").and_then(|r| r.as_str()).unwrap_or("user");
            let mut parts: Vec<Value> = Vec::new();
            match m.get("content") {
                Some(Value::String(s)) => {
                    parts.push(json!({ "text": s }));
                }
                Some(Value::Array(arr)) => {
                    for p in arr {
                        match p.get("type").and_then(|t| t.as_str()).unwrap_or("text") {
                            "text" => parts.push(json!({ "text": p["text"] })),
                            "image_url" => {
                                if let Some(url) =
                                    p.pointer("/image_url/url").and_then(|u| u.as_str())
                                {
                                    if let Some((mime, data)) = data_url_parts(url) {
                                        parts.push(json!({ "inlineData": { "mimeType": mime, "data": data } }));
                                    } else {
                                        parts.push(json!({ "fileData": { "mimeType": "image/jpeg", "fileUri": url } }));
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            // Assistant tool_calls -> functionCall parts.
            if let Some(calls) = m.get("tool_calls").and_then(|c| c.as_array()) {
                for c in calls {
                    let name = c.pointer("/function/name").and_then(|n| n.as_str()).unwrap_or("");
                    let args = c
                        .pointer("/function/arguments")
                        .and_then(|a| a.as_str())
                        .and_then(|s| serde_json::from_str::<Value>(s).ok())
                        .unwrap_or(json!({}));
                    parts.push(json!({ "functionCall": { "name": name, "args": args } }));
                }
            }
            // Tool results -> functionResponse parts in a user turn.
            if role == "tool" {
                let name = m.get("name").and_then(|n| n.as_str()).unwrap_or("tool");
                let result = m
                    .get("content")
                    .map(|c| match c {
                        Value::String(s) => json!({ "output": s }),
                        other => json!({ "output": other }),
                    })
                    .unwrap_or(json!({}));
                contents.push(json!({ "role": "user", "parts": [ { "functionResponse": { "name": name, "response": result } } ] }));
                continue;
            }
            if !parts.is_empty() {
                contents.push(json!({
                    "role": if role == "assistant" { "model" } else { "user" },
                    "parts": parts,
                }));
            }
        }
        out["contents"] = Value::Array(contents);

        let mut cfg = json!({ "maxOutputTokens": openai_max_tokens(payload) });
        if let Some(t) = payload.get("temperature") {
            cfg["temperature"] = t.clone();
        }
        if let Some(t) = payload.get("top_p") {
            cfg["topP"] = t.clone();
        }
        if let Some(s) = payload.get("stop").and_then(|s| s.as_array()) {
            cfg["stopSequences"] = json!(s);
        }
        out["generationConfig"] = cfg;

        if let Some(tools) = payload.get("tools").and_then(|t| t.as_array()) {
            let mut decls = Vec::new();
            for t in tools {
                if let Some(f) = t.get("function") {
                    decls.push(json!({
                        "name": f.get("name"),
                        "description": f.get("description"),
                        "parameters": f.get("parameters"),
                    }));
                }
            }
            if !decls.is_empty() {
                out["tools"] = json!({ "functionDeclarations": decls });
            }
        }
        out
    }

    pub fn response_to_openai(v: &Value, remote_model: &str) -> Value {
        let mut content = String::new();
        let mut tool_calls = Vec::new();
        let mut finish = "stop";
        let mut prompt = 0i64;
        let mut comp = 0i64;

        if let Some(cands) = v.get("candidates").and_then(|c| c.as_array()) {
            if let Some(c) = cands.first() {
                if let Some(parts) = c.pointer("/content/parts").and_then(|p| p.as_array()) {
                    for p in parts {
                        if let Some(t) = p.get("text").and_then(|t| t.as_str()) {
                            content.push_str(t);
                        }
                        if let Some(fc) = p.get("functionCall") {
                            let name = fc.get("name").and_then(|n| n.as_str()).unwrap_or("");
                            tool_calls.push(json!({
                                "id": format!("call_{name}"),
                                "type": "function",
                                "function": {
                                    "name": name,
                                    "arguments": fc.get("args").cloned().unwrap_or(json!({})).to_string(),
                                }
                            }));
                        }
                    }
                }
                match c.get("finishReason").and_then(|f| f.as_str()).unwrap_or("STOP") {
                    "MAX_TOKENS" => finish = "length",
                    "SAFETY" | "RECITATION" | "PROHIBITED_CONTENT" => finish = "content_filter",
                    _ => {}
                }
            }
        }
        if let Some(u) = v.get("usageMetadata") {
            prompt = u.get("promptTokenCount").and_then(|x| x.as_i64()).unwrap_or(0);
            comp = u
                .get("candidatesTokenCount")
                .or_else(|| u.get("totalTokenCount"))
                .and_then(|x| x.as_i64())
                .unwrap_or(0);
        }
        if !tool_calls.is_empty() {
            finish = "tool_calls";
        }
        let mut message = json!({ "role": "assistant", "content": if content.is_empty() { Value::Null } else { Value::String(content) } });
        if !tool_calls.is_empty() {
            message["tool_calls"] = Value::Array(tool_calls);
        }
        json!({
            "id": "chatcmpl-gemini",
            "object": "chat.completion",
            "created": 0,
            "model": remote_model,
            "choices": [ { "index": 0, "message": message, "finish_reason": finish } ],
            "usage": { "prompt_tokens": prompt, "completion_tokens": comp, "total_tokens": prompt + comp }
        })
    }
}

// ---------------------------------------------------------------------------
// Streaming conversion: native SSE -> OpenAI chunks
// ---------------------------------------------------------------------------

/// Split a `data:image/png;base64,XXXX` URL into (mime, base64 data).
fn data_url_parts(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("data:")?;
    let (mime, data) = rest.split_once(";base64,")?;
    Some((mime, data))
}

#[derive(Debug)]
pub struct StreamConverter {
    protocol: Protocol,
    model: String,
    started: bool,
    tool_index: i64,
    pub prompt_tokens: Option<i64>,
    pub completion_tokens: Option<i64>,
}

impl StreamConverter {
    pub fn new(protocol: Protocol, remote_model: &str) -> Self {
        Self {
            protocol,
            model: remote_model.to_string(),
            started: false,
            tool_index: 0,
            prompt_tokens: None,
            completion_tokens: None,
        }
    }

    fn chunk(&self, delta: Value, finish: Option<&str>) -> Value {
        json!({
            "id": format!("chatcmpl-{}", self.protocol_tag()),
            "object": "chat.completion.chunk",
            "created": 0,
            "model": self.model,
            "choices": [ { "index": 0, "delta": delta, "finish_reason": finish.map(Value::from).unwrap_or(Value::Null) } ]
        })
    }

    fn protocol_tag(&self) -> &'static str {
        match self.protocol {
            Protocol::Anthropic => "anthropic",
            Protocol::Gemini => "gemini",
            Protocol::OpenAi => "openai",
        }
    }

    fn open(&mut self) -> Option<Value> {
        if self.started {
            return None;
        }
        self.started = true;
        Some(self.chunk(json!({ "role": "assistant", "content": "" }), None))
    }

    /// Feed one upstream SSE `data:` payload; returns OpenAI chunk JSONs to emit.
    pub fn feed(&mut self, data: &str) -> Vec<String> {
        let v: Value = match serde_json::from_str(data) {
            Ok(v) => v,
            Err(_) => return vec![],
        };
        let mut out: Vec<String> = Vec::new();

        match self.protocol {
            Protocol::OpenAi => vec![data.to_string()],
            Protocol::Anthropic => {
                match v.get("type").and_then(|t| t.as_str()).unwrap_or("") {
                    "message_start" => {
                        self.prompt_tokens =
                            v.pointer("/message/usage/input_tokens").and_then(|x| x.as_i64());
                        if let Some(c) = self.open() {
                            out.push(c.to_string());
                        }
                    }
                    "content_block_start" => {
                        if v.pointer("/content_block/type").and_then(|t| t.as_str()) == Some("tool_use") {
                            if let Some(c) = self.open() {
                                out.push(c.to_string());
                            }
                            let name = v
                                .pointer("/content_block/name")
                                .and_then(|n| n.as_str())
                                .unwrap_or("");
                            let id = v.pointer("/content_block/id").and_then(|n| n.as_str()).unwrap_or("tool_0");
                            let chunk = self.chunk(
                                json!({ "tool_calls": [ {
                                    "index": v.get("index").and_then(|i| i.as_i64()).unwrap_or(self.tool_index),
                                    "id": id,
                                    "type": "function",
                                    "function": { "name": name, "arguments": "" }
                                } ] }),
                                None,
                            );
                            self.tool_index += 1;
                            out.push(chunk.to_string());
                        } else if let Some(c) = self.open() {
                            out.push(c.to_string());
                        }
                    }
                    "content_block_delta" => {
                        match v.pointer("/delta/type").and_then(|t| t.as_str()).unwrap_or("") {
                            "text_delta" => {
                                if let Some(t) = v.pointer("/delta/text").and_then(|x| x.as_str()) {
                                    if !t.is_empty() {
                                        let chunk = self.chunk(json!({ "content": t }), None);
                                        out.push(chunk.to_string());
                                    }
                                }
                            }
                            "input_json_delta" => {
                                if let Some(p) = v.pointer("/delta/partial_json").and_then(|x| x.as_str()) {
                                    if !p.is_empty() {
                                        let chunk = self.chunk(
                                            json!({ "tool_calls": [ {
                                                "index": 0,
                                                "function": { "arguments": p }
                                            } ] }),
                                            None,
                                        );
                                        out.push(chunk.to_string());
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    "message_delta" => {
                        self.completion_tokens =
                            v.pointer("/usage/output_tokens").and_then(|x| x.as_i64());
                        let finish = match v
                            .pointer("/delta/stop_reason")
                            .and_then(|s| s.as_str())
                            .unwrap_or("end_turn")
                        {
                            "max_tokens" => "length",
                            "tool_use" => "tool_calls",
                            _ => "stop",
                        };
                        let chunk = self.chunk(json!({}), Some(finish));
                        out.push(chunk.to_string());
                    }
                    "message_stop" => {
                        let chunk = self.chunk(json!({}), Some("stop"));
                        out.push(chunk.to_string());
                    }
                    _ => {}
                }
                out
            }
            Protocol::Gemini => {
                if let Some(u) = v.get("usageMetadata") {
                    self.prompt_tokens =
                        u.get("promptTokenCount").and_then(|x| x.as_i64()).or(self.prompt_tokens);
                    let cand_tok = u
                        .get("candidatesTokenCount")
                        .or_else(|| u.get("totalTokenCount"))
                        .and_then(|x| x.as_i64());
                    if cand_tok.unwrap_or(0) > 0 {
                        self.completion_tokens = cand_tok;
                    }
                }
                if let Some(parts) = v.pointer("/candidates/0/content/parts").and_then(|p| p.as_array()) {
                    for p in parts {
                        if let Some(t) = p.get("text").and_then(|t| t.as_str()) {
                            if !t.is_empty() {
                                if let Some(c) = self.open() {
                                    out.push(c.to_string());
                                }
                                let chunk = self.chunk(json!({ "content": t }), None);
                                out.push(chunk.to_string());
                            }
                        }
                    }
                }
                if let Some(fr) = v.pointer("/candidates/0/finishReason").and_then(|f| f.as_str()) {
                    let finish = match fr {
                        "MAX_TOKENS" => "length",
                        "SAFETY" | "RECITATION" | "PROHIBITED_CONTENT" => "content_filter",
                        _ => "stop",
                    };
                    let chunk = self.chunk(json!({}), Some(finish));
                    out.push(chunk.to_string());
                }
                out
            }
        }
    }

    /// Final chunks to emit when the upstream stream ends (usage + [DONE]).
    pub fn finalize(&mut self) -> Vec<String> {
        if self.protocol == Protocol::OpenAi {
            return vec!["[DONE]".into()];
        }
        let mut out = Vec::new();
        let usage = json!({
            "prompt_tokens": self.prompt_tokens.unwrap_or(0),
            "completion_tokens": self.completion_tokens.unwrap_or(0),
            "total_tokens": self.prompt_tokens.unwrap_or(0) + self.completion_tokens.unwrap_or(0)
        });
        out.push(
            json!({
                "id": format!("chatcmpl-{}", self.protocol_tag()),
                "object": "chat.completion.chunk",
                "created": 0,
                "model": self.model,
                "choices": [],
                "usage": usage
            })
            .to_string(),
        );
        out.push("[DONE]".into());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_paths() {
        assert_eq!(Protocol::OpenAi.chat_path("m", false), "/chat/completions");
        assert_eq!(Protocol::Anthropic.chat_path("m", true), "/v1/messages");
        assert_eq!(
            Protocol::Gemini.chat_path("gemini-2.5-pro", false),
            "/v1beta/models/gemini-2.5-pro:generateContent"
        );
        assert!(Protocol::Gemini.chat_path("m", true).contains(":streamGenerateContent?alt=sse"));
        assert_eq!(Protocol::Anthropic.auth_headers("tok").len(), 2);
        assert_eq!(Protocol::Gemini.auth_headers("tok").len(), 1);
    }

    #[test]
    fn anthropic_request_conversion() {
        let payload = json!({
            "model": "gemini", // replaced upstream
            "max_tokens": 1024,
            "system": "You are helpful.",
            "messages": [
                { "role": "user", "content": [ { "type": "text", "text": "hi" },
                    { "type": "image_url", "image_url": { "url": "data:image/png;base64,AAA" } } ] }
            ],
            "tools": [ { "type": "function", "function": { "name": "get_weather", "parameters": {"type": "object"} } } ],
            "tool_choice": "auto"
        });
        let out = anthropic::build_request(&payload, "claude-sonnet-4");
        assert_eq!(out["model"], "claude-sonnet-4");
        assert_eq!(out["max_tokens"], 1024);
        assert_eq!(out["system"], "You are helpful.");
        let blocks = out["messages"][0]["content"].as_array().unwrap();
        assert_eq!(blocks[0]["type"], "text");
        assert_eq!(blocks[1]["source"]["media_type"], "image/png");
        assert_eq!(blocks[1]["source"]["data"], "AAA");
        assert_eq!(out["tools"][0]["name"], "get_weather");
        assert_eq!(out["tool_choice"]["type"], "auto");
    }

    #[test]
    fn anthropic_defaults_max_tokens_and_tool_results() {
        let payload = json!({
            "messages": [
                { "role": "assistant", "tool_calls": [ { "id": "t1", "function": { "name": "f", "arguments": "{\"a\":1}" } } ] },
                { "role": "tool", "tool_call_id": "t1", "content": "42" }
            ]
        });
        let out = anthropic::build_request(&payload, "m");
        assert_eq!(out["max_tokens"], 4096, "anthropic requires max_tokens");
        assert_eq!(out["messages"][0]["content"][0]["type"], "tool_use");
        assert_eq!(out["messages"][0]["content"][0]["input"]["a"], 1);
        assert_eq!(out["messages"][1]["role"], "user");
        assert_eq!(out["messages"][1]["content"][0]["type"], "tool_result");
        assert_eq!(out["messages"][1]["content"][0]["content"], "42");
    }

    #[test]
    fn anthropic_response_conversion() {
        let body = json!({
            "id": "msg_01",
            "content": [
                { "type": "text", "text": "الجواب" },
                { "type": "tool_use", "id": "tu", "name": "f", "input": {"a": 2} }
            ],
            "stop_reason": "tool_use",
            "usage": { "input_tokens": 11, "output_tokens": 7 }
        });
        let out = anthropic::response_to_openai(&body, "claude");
        assert_eq!(out["choices"][0]["message"]["content"], "الجواب");
        assert_eq!(out["choices"][0]["finish_reason"], "tool_calls");
        assert_eq!(out["usage"]["prompt_tokens"], 11);
        assert_eq!(out["usage"]["total_tokens"], 18);
        let tc = &out["choices"][0]["message"]["tool_calls"][0];
        assert_eq!(tc["function"]["name"], "f");
        assert_eq!(tc["function"]["arguments"], "{\"a\":2}");
    }

    #[test]
    fn gemini_request_conversion() {
        let payload = json!({
            "model": "x", "temperature": 0.2, "max_tokens": 512,
            "messages": [
                { "role": "system", "content": "sys" },
                { "role": "user", "content": "مرحبا" }
            ]
        });
        let out = gemini::build_request(&payload, "gemini-2.5-flash");
        assert_eq!(out["systemInstruction"]["parts"][0]["text"], "sys");
        assert_eq!(out["contents"][0]["role"], "user");
        assert_eq!(out["contents"][0]["parts"][0]["text"], "مرحبا");
        assert_eq!(out["generationConfig"]["maxOutputTokens"], 512);
        assert_eq!(out["generationConfig"]["temperature"], 0.2);
    }

    #[test]
    fn gemini_response_conversion() {
        let body = json!({
            "candidates": [ { "content": { "parts": [ { "text": "سلام" } ] }, "finishReason": "STOP" } ],
            "usageMetadata": { "promptTokenCount": 5, "candidatesTokenCount": 3 }
        });
        let out = gemini::response_to_openai(&body, "gemini-2.5-flash");
        assert_eq!(out["choices"][0]["message"]["content"], "سلام");
        assert_eq!(out["choices"][0]["finish_reason"], "stop");
        assert_eq!(out["usage"]["completion_tokens"], 3);
    }

    #[test]
    fn anthropic_stream_conversion() {
        let mut c = StreamConverter::new(Protocol::Anthropic, "claude");
        let mut all = String::new();
        for ev in [
            r#"{"type":"message_start","message":{"usage":{"input_tokens":9}}}"#,
            r#"{"type":"content_block_start","index":0,"content_block":{"type":"text"}}"#,
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"أهلا"}}"#,
            r#"{"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":4}}"#,
            r#"{"type":"message_stop"}"#,
        ] {
            for chunk in c.feed(ev) {
                all.push_str(&chunk);
            }
        }
        for f in c.finalize() {
            all.push_str(&f);
        }
        assert!(all.contains("\"role\":\"assistant\""), "must open with role chunk: {all}");
        assert!(all.contains("أهلا"));
        assert!(all.contains("\"finish_reason\":\"stop\""));
        assert!(all.contains("\"prompt_tokens\":9"));
        assert!(all.contains("\"completion_tokens\":4"));
        assert!(all.contains("[DONE]"));
        assert_eq!(c.prompt_tokens, Some(9));
        assert_eq!(c.completion_tokens, Some(4));
    }

    #[test]
    fn gemini_stream_conversion() {
        let mut c = StreamConverter::new(Protocol::Gemini, "gemini");
        let mut all = String::new();
        for ev in [
            r#"{"candidates":[{"content":{"parts":[{"text":"hi "}]}}],"usageMetadata":{"promptTokenCount":4}}"#,
            r#"{"candidates":[{"content":{"parts":[{"text":"there"}]},"finishReason":"STOP"}],"usageMetadata":{"promptTokenCount":4,"candidatesTokenCount":2}}"#,
        ] {
            for chunk in c.feed(ev) {
                all.push_str(&chunk);
            }
        }
        for f in c.finalize() {
            all.push_str(&f);
        }
        assert!(all.contains("\"content\":\"hi \""));
        assert!(all.contains("\"content\":\"there\""));
        assert!(all.contains("\"finish_reason\":\"stop\""));
        assert_eq!(c.completion_tokens, Some(2));
        assert!(all.contains("[DONE]"));
    }

    #[test]
    fn tool_streaming_anthropic() {
        let mut c = StreamConverter::new(Protocol::Anthropic, "claude");
        let mut all = String::new();
        for ev in [
            r#"{"type":"message_start","message":{"usage":{"input_tokens":3}}}"#,
            r#"{"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":"t9","name":"get_weather"}}"#,
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":"{\"city\":\"Jed\"}"}}"#,
            r#"{"type":"message_delta","delta":{"stop_reason":"tool_use"},"usage":{"output_tokens":2}}"#,
        ] {
            for chunk in c.feed(ev) {
                all.push_str(&chunk);
            }
        }
        assert!(all.contains("\"name\":\"get_weather\""), "tool name chunk: {all}");
        assert!(all.contains("\"arguments\":\"{\\\"city\\\":\\\"Jed\\\"}\""));
        assert!(all.contains("\"finish_reason\":\"tool_calls\""));
    }

    #[test]
    fn openai_passthrough() {
        let p = parse_protocol("openai");
        assert_eq!(p, Protocol::OpenAi);
        assert!(!p.needs_conversion());
        let mut c = StreamConverter::new(Protocol::OpenAi, "m");
        assert_eq!(c.feed(r#"{"choices":[{"delta":{"content":"x"}}]}"#), vec![r#"{"choices":[{"delta":{"content":"x"}}]}"#]);
        assert_eq!(c.finalize(), vec!["[DONE]"]);
    }
}
