use async_stream::try_stream;
use futures_util::{Stream, StreamExt};
use reqwest::Client;
use serde_json::{Value, json};

use crate::config::ProviderConfig;
use crate::error::AiError;
use crate::types::{ChatRequest, ChatResponse, ProviderKind, Role, StreamChunk};

fn build_openai_payload(req: &ChatRequest, model: &str, stream: bool) -> Value {
    let messages: Vec<Value> = req
        .messages
        .iter()
        .map(|m| json!({ "role": m.role.as_str(), "content": m.content }))
        .collect();
    let mut payload = json!({
        "model": model,
        "messages": messages,
        "stream": stream,
    });
    if let Some(temp) = req.temperature {
        payload["temperature"] = json!(temp);
    }
    if let Some(max_tokens) = req.max_tokens {
        payload["max_tokens"] = json!(max_tokens);
    }
    payload
}

fn build_anthropic_payload(req: &ChatRequest, model: &str, stream: bool) -> Value {
    let mut system_parts = Vec::new();
    let mut messages = Vec::new();
    for msg in &req.messages {
        match msg.role {
            Role::System => system_parts.push(msg.content.as_str()),
            Role::User | Role::Assistant => messages.push(json!({
                "role": msg.role.as_str(),
                "content": msg.content,
            })),
        }
    }
    let mut payload = json!({
        "model": model,
        "messages": messages,
        "max_tokens": req.max_tokens.unwrap_or(1024),
        "stream": stream,
    });
    if !system_parts.is_empty() {
        payload["system"] = json!(system_parts.join("\n"));
    }
    if let Some(temp) = req.temperature {
        payload["temperature"] = json!(temp);
    }
    payload
}

fn build_google_payload(req: &ChatRequest) -> Value {
    let mut system_parts = Vec::new();
    let mut contents = Vec::new();
    for msg in &req.messages {
        match msg.role {
            Role::System => system_parts.push(msg.content.as_str()),
            Role::User => contents.push(json!({
                "role": "user",
                "parts": [{ "text": msg.content }],
            })),
            Role::Assistant => contents.push(json!({
                "role": "model",
                "parts": [{ "text": msg.content }],
            })),
        }
    }
    let mut payload = json!({ "contents": contents });
    if !system_parts.is_empty() {
        payload["systemInstruction"] = json!({
            "parts": [{ "text": system_parts.join("\n") }],
        });
    }
    let mut gen_cfg = serde_json::Map::new();
    if let Some(temp) = req.temperature {
        gen_cfg.insert("temperature".to_owned(), json!(temp));
    }
    if let Some(max_tokens) = req.max_tokens {
        gen_cfg.insert("maxOutputTokens".to_owned(), json!(max_tokens));
    }
    if !gen_cfg.is_empty() {
        payload["generationConfig"] = Value::Object(gen_cfg);
    }
    payload
}

fn build_request(
    client: &Client,
    kind: ProviderKind,
    cfg: &ProviderConfig,
    req: &ChatRequest,
    model: &str,
    stream: bool,
) -> Result<reqwest::RequestBuilder, AiError> {
    let base = cfg.base_url.trim_end_matches('/');
    match kind {
        ProviderKind::OpenAiCompat | ProviderKind::Ollama | ProviderKind::LmStudio => {
            let url = format!("{base}/v1/chat/completions");
            let mut builder = client.post(url).json(&build_openai_payload(req, model, stream));
            if let Some(key) = &cfg.api_key {
                builder = builder.bearer_auth(key);
            }
            Ok(builder)
        }
        ProviderKind::AnthropicCompat => {
            let key = cfg.api_key.as_deref().ok_or_else(|| {
                AiError::UnconfiguredProvider {
                    provider: kind.to_string(),
                }
            })?;
            let url = format!("{base}/v1/messages");
            Ok(client
                .post(url)
                .header("x-api-key", key)
                .header("anthropic-version", "2023-06-01")
                .json(&build_anthropic_payload(req, model, stream)))
        }
        ProviderKind::GoogleGenAi => {
            let key = cfg.api_key.as_deref().ok_or_else(|| {
                AiError::UnconfiguredProvider {
                    provider: kind.to_string(),
                }
            })?;
            let url = if stream {
                format!("{base}/v1beta/models/{model}:streamGenerateContent?alt=sse&key={key}")
            } else {
                format!("{base}/v1beta/models/{model}:generateContent?key={key}")
            };
            Ok(client.post(url).json(&build_google_payload(req)))
        }
    }
}

pub(crate) async fn send_completion(
    client: &Client,
    kind: ProviderKind,
    cfg: &ProviderConfig,
    req: &ChatRequest,
    fallback_used: bool,
) -> Result<ChatResponse, AiError> {
    let model = req.model.clone().unwrap_or_else(|| cfg.model.clone());
    let builder = build_request(client, kind, cfg, req, &model, false)?;
    let resp = builder.send().await.map_err(|source| AiError::Transport {
        provider: kind.to_string(),
        source,
    })?;

    let status = resp.status();
    let body = resp.text().await.map_err(|source| AiError::Transport {
        provider: kind.to_string(),
        source,
    })?;
    if !status.is_success() {
        return Err(AiError::HttpStatus {
            provider: kind.to_string(),
            status: status.as_u16(),
            body,
        });
    }

    let json: Value = serde_json::from_str(&body).map_err(|e| AiError::Parse {
        provider: kind.to_string(),
        message: e.to_string(),
    })?;
    let content = extract_completion_text(kind, &json).ok_or_else(|| AiError::Parse {
        provider: kind.to_string(),
        message: "missing content text in response".to_owned(),
    })?;

    Ok(ChatResponse {
        provider_used: kind,
        model,
        content,
        fallback_used,
    })
}

pub(crate) async fn open_stream(
    client: &Client,
    kind: ProviderKind,
    cfg: &ProviderConfig,
    req: &ChatRequest,
) -> Result<impl Stream<Item = Result<StreamChunk, AiError>> + Send + 'static, AiError> {
    let model = req.model.clone().unwrap_or_else(|| cfg.model.clone());
    let builder = build_request(client, kind, cfg, req, &model, true)?;
    let resp = builder.send().await.map_err(|source| AiError::Transport {
        provider: kind.to_string(),
        source,
    })?;
    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(AiError::HttpStatus {
            provider: kind.to_string(),
            status: status.as_u16(),
            body,
        });
    }

    let mut byte_stream = resp.bytes_stream();
    let stream = try_stream! {
        let mut buffer = String::new();
        while let Some(item) = byte_stream.next().await {
            let chunk = item.map_err(|source| AiError::Transport {
                provider: kind.to_string(),
                source,
            })?;
            buffer.push_str(&String::from_utf8_lossy(&chunk));

            while let Some(pos) = buffer.find('\n') {
                let line = buffer[..pos].trim_end_matches('\r').to_owned();
                buffer.drain(..=pos);
                if let Some(delta) = parse_sse_line(kind, &line) {
                    if delta.is_done {
                        yield StreamChunk {
                            delta: String::new(),
                            done: true,
                            provider_used: Some(kind),
                        };
                        return;
                    }
                    if !delta.text.is_empty() {
                        yield StreamChunk {
                            delta: delta.text,
                            done: false,
                            provider_used: Some(kind),
                        };
                    }
                }
            }
        }
        yield StreamChunk {
            delta: String::new(),
            done: true,
            provider_used: Some(kind),
        };
    };

    Ok(stream)
}

struct SseDelta {
    text: String,
    is_done: bool,
}

fn extract_completion_text(kind: ProviderKind, json: &Value) -> Option<String> {
    match kind {
        ProviderKind::OpenAiCompat | ProviderKind::Ollama | ProviderKind::LmStudio => json
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .map(str::to_owned),
        ProviderKind::AnthropicCompat => json
            .pointer("/content/0/text")
            .and_then(Value::as_str)
            .map(str::to_owned),
        ProviderKind::GoogleGenAi => json
            .pointer("/candidates/0/content/parts/0/text")
            .and_then(Value::as_str)
            .map(str::to_owned),
    }
}

fn parse_sse_line(kind: ProviderKind, line: &str) -> Option<SseDelta> {
    let payload = line.strip_prefix("data:")?.trim();
    if payload == "[DONE]" {
        return Some(SseDelta {
            text: String::new(),
            is_done: true,
        });
    }
    let json: Value = serde_json::from_str(payload).ok()?;
    match kind {
        ProviderKind::OpenAiCompat | ProviderKind::Ollama | ProviderKind::LmStudio => {
            let text = json
                .pointer("/choices/0/delta/content")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            Some(SseDelta {
                text,
                is_done: false,
            })
        }
        ProviderKind::AnthropicCompat => {
            if json.get("type").and_then(Value::as_str) == Some("message_stop") {
                return Some(SseDelta {
                    text: String::new(),
                    is_done: true,
                });
            }
            let text = json
                .pointer("/delta/text")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            Some(SseDelta {
                text,
                is_done: false,
            })
        }
        ProviderKind::GoogleGenAi => {
            let text = json
                .pointer("/candidates/0/content/parts/0/text")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            Some(SseDelta {
                text,
                is_done: false,
            })
        }
    }
}
