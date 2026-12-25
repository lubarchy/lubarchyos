use std::time::Duration;

use futures_util::Stream;
use reqwest::Client;
use tracing::{debug, warn};

use crate::config::RouterConfig;
use crate::error::AiError;
use crate::providers;
use crate::types::{ChatRequest, ChatResponse, ProviderKind, StreamChunk};

/// Provider-agnostic router with exponential backoff retries and offline fallback.
#[derive(Debug, Clone)]
pub struct AiRouter {
    config: RouterConfig,
    client: Client,
}

impl AiRouter {
    pub fn new(config: RouterConfig) -> Result<Self, AiError> {
        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()
            .map_err(|e| AiError::Config(format!("failed to build HTTP client: {e}")))?;
        Ok(Self { config, client })
    }

    pub fn from_env() -> Result<Self, AiError> {
        Self::new(RouterConfig::from_env())
    }

    pub fn config(&self) -> &RouterConfig {
        &self.config
    }

    pub fn candidate_order(&self, requested: Option<ProviderKind>) -> Vec<ProviderKind> {
        let primary = requested.unwrap_or(self.config.default_provider);
        let mut order = Vec::new();
        if self.config.providers.contains_key(&primary) {
            order.push(primary);
        }
        for fallback in &self.config.fallback_chain {
            if self.config.providers.contains_key(fallback) && !order.contains(fallback) {
                order.push(*fallback);
            }
        }
        order
    }

    /// Sends a completion request with retries on transient errors and fallback across providers.
    pub async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse, AiError> {
        let order = self.candidate_order(req.provider);
        if order.is_empty() {
            return Err(AiError::AllProvidersFailed {
                details: "no providers configured".to_owned(),
            });
        }

        let mut errors = Vec::new();
        for (idx, kind) in order.iter().copied().enumerate() {
            let Some(cfg) = self.config.providers.get(&kind) else {
                continue;
            };
            let fallback_used = idx > 0;
            for attempt in 0..=self.config.max_retries {
                match providers::send_completion(&self.client, kind, cfg, req, fallback_used).await
                {
                    Ok(resp) => return Ok(resp),
                    Err(err) => {
                        let retryable = err.is_retryable() && attempt < self.config.max_retries;
                        if retryable {
                            let delay_ms = self
                                .config
                                .base_backoff_ms
                                .saturating_mul(1u64.checked_shl(attempt).unwrap_or(8));
                            debug!(
                                provider = %kind,
                                attempt,
                                delay_ms,
                                error = %err,
                                "retrying transient provider error"
                            );
                            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                        } else {
                            warn!(provider = %kind, error = %err, "provider attempt failed");
                            errors.push(format!("{kind}: {err}"));
                            break;
                        }
                    }
                }
            }
        }

        Err(AiError::AllProvidersFailed {
            details: errors.join(" | "),
        })
    }

    /// Opens a streaming completion across the candidate order with fallback before first byte.
    pub async fn stream_chat(
        &self,
        req: &ChatRequest,
    ) -> Result<
        (
            ProviderKind,
            impl Stream<Item = Result<StreamChunk, AiError>> + Send + 'static,
        ),
        AiError,
    > {
        let order = self.candidate_order(req.provider);
        if order.is_empty() {
            return Err(AiError::AllProvidersFailed {
                details: "no providers configured".to_owned(),
            });
        }

        let mut errors = Vec::new();
        for kind in order {
            let Some(cfg) = self.config.providers.get(&kind) else {
                continue;
            };
            match providers::open_stream(&self.client, kind, cfg, req).await {
                Ok(stream) => return Ok((kind, stream)),
                Err(err) => {
                    warn!(provider = %kind, error = %err, "stream open failed");
                    errors.push(format!("{kind}: {err}"));
                }
            }
        }

        Err(AiError::AllProvidersFailed {
            details: errors.join(" | "),
        })
    }
}
