//! Provider-agnostic connector router for Lubarchy OS.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod config;
pub mod error;
mod providers;
pub mod router;
pub mod types;

pub use config::{ProviderConfig, RouterConfig};
pub use error::AiError;
pub use router::AiRouter;
pub use types::{ChatRequest, ChatResponse, Message, ProviderKind, Role, StreamChunk};

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use axum::Router;
    use axum::extract::State;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use axum::routing::post;
    use axum::{Json, body::Body};
    use futures_util::StreamExt;
    use serde_json::json;
    use tokio::net::TcpListener;

    use super::*;

    async fn spawn_mock(app: Router) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn retries_transient_500_and_succeeds() {
        let hits = Arc::new(AtomicUsize::new(0));
        let app = Router::new()
            .route(
                "/v1/chat/completions",
                post(|State(hits): State<Arc<AtomicUsize>>| async move {
                    let n = hits.fetch_add(1, Ordering::SeqCst);
                    if n == 0 {
                        (StatusCode::INTERNAL_SERVER_ERROR, "temp failure").into_response()
                    } else {
                        (
                            StatusCode::OK,
                            Json(json!({
                                "choices": [{ "message": { "content": "recovered" } }]
                            })),
                        )
                            .into_response()
                    }
                }),
            )
            .with_state(hits.clone());

        let base = spawn_mock(app).await;
        let mut providers = HashMap::new();
        providers.insert(
            ProviderKind::OpenAiCompat,
            ProviderConfig {
                base_url: base,
                model: "test-model".to_owned(),
                api_key: Some("k".to_owned()),
            },
        );
        let router = AiRouter::new(RouterConfig {
            providers,
            default_provider: ProviderKind::OpenAiCompat,
            fallback_chain: vec![ProviderKind::OpenAiCompat],
            max_retries: 2,
            base_backoff_ms: 5,
            timeout_secs: 5,
        })
        .unwrap();

        let resp = router
            .chat(&ChatRequest {
                provider: None,
                model: None,
                messages: vec![Message::user("ping")],
                temperature: None,
                max_tokens: None,
            })
            .await
            .unwrap();

        assert_eq!(resp.content, "recovered");
        assert!(!resp.fallback_used);
        assert_eq!(hits.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn falls_back_to_local_ollama_when_primary_fails() {
        let failing = Router::new().route(
            "/v1/messages",
            post(|| async { (StatusCode::BAD_GATEWAY, "offline").into_response() }),
        );
        let ollama = Router::new().route(
            "/v1/chat/completions",
            post(|| async {
                Json(json!({
                    "choices": [{ "message": { "content": "local-reply" } }]
                }))
            }),
        );

        let fail_url = spawn_mock(failing).await;
        let ollama_url = spawn_mock(ollama).await;

        let mut providers = HashMap::new();
        providers.insert(
            ProviderKind::AnthropicCompat,
            ProviderConfig {
                base_url: fail_url,
                model: "remote".to_owned(),
                api_key: Some("k".to_owned()),
            },
        );
        providers.insert(
            ProviderKind::Ollama,
            ProviderConfig {
                base_url: ollama_url,
                model: "local".to_owned(),
                api_key: None,
            },
        );

        let router = AiRouter::new(RouterConfig {
            providers,
            default_provider: ProviderKind::AnthropicCompat,
            fallback_chain: vec![ProviderKind::AnthropicCompat, ProviderKind::Ollama],
            max_retries: 0,
            base_backoff_ms: 5,
            timeout_secs: 5,
        })
        .unwrap();

        let resp = router
            .chat(&ChatRequest {
                provider: None,
                model: None,
                messages: vec![Message::user("hello")],
                temperature: None,
                max_tokens: None,
            })
            .await
            .unwrap();

        assert_eq!(resp.provider_used, ProviderKind::Ollama);
        assert_eq!(resp.content, "local-reply");
        assert!(resp.fallback_used);
    }

    #[tokio::test]
    async fn streams_sse_chunks_from_google_and_openai_protocols() {
        let google = Router::new().route(
            "/v1beta/models/g-test:streamGenerateContent",
            post(|| async {
                let body = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Hi \"}]}}]}\n\n\
                            data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"there\"}]}}]}\n\n";
                axum::response::Response::builder()
                    .header("content-type", "text/event-stream")
                    .body(Body::from(body))
                    .unwrap()
            }),
        );
        let base = spawn_mock(google).await;
        let mut providers = HashMap::new();
        providers.insert(
            ProviderKind::GoogleGenAi,
            ProviderConfig {
                base_url: base,
                model: "g-test".to_owned(),
                api_key: Some("gk".to_owned()),
            },
        );

        let router = AiRouter::new(RouterConfig {
            providers,
            default_provider: ProviderKind::GoogleGenAi,
            fallback_chain: vec![ProviderKind::GoogleGenAi],
            max_retries: 0,
            base_backoff_ms: 5,
            timeout_secs: 5,
        })
        .unwrap();

        let (used, stream) = router
            .stream_chat(&ChatRequest {
                provider: None,
                model: None,
                messages: vec![Message::user("greet")],
                temperature: None,
                max_tokens: None,
            })
            .await
            .unwrap();
        assert_eq!(used, ProviderKind::GoogleGenAi);

        let chunks: Vec<StreamChunk> = stream.map(|c| c.unwrap()).collect().await;
        let combined: String = chunks.iter().map(|c| c.delta.as_str()).collect();
        assert_eq!(combined, "Hi there");
        assert!(chunks.last().unwrap().done);
    }
}
