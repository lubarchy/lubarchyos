use std::collections::HashMap;
use std::env;
use std::str::FromStr;

use crate::types::ProviderKind;

/// Endpoint and default model configuration for one provider.
#[derive(Debug, Clone)]
pub struct ProviderConfig {
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
}

/// Global routing configuration for `AiRouter`.
#[derive(Debug, Clone)]
pub struct RouterConfig {
    pub providers: HashMap<ProviderKind, ProviderConfig>,
    pub default_provider: ProviderKind,
    pub fallback_chain: Vec<ProviderKind>,
    pub max_retries: u32,
    pub base_backoff_ms: u64,
    pub timeout_secs: u64,
}

impl Default for RouterConfig {
    fn default() -> Self {
        let mut providers = HashMap::new();
        providers.insert(
            ProviderKind::Ollama,
            ProviderConfig {
                base_url: "http://127.0.0.1:11434".to_owned(),
                model: "qwen2.5-coder".to_owned(),
                api_key: None,
            },
        );
        providers.insert(
            ProviderKind::LmStudio,
            ProviderConfig {
                base_url: "http://127.0.0.1:1234".to_owned(),
                model: "local-model".to_owned(),
                api_key: None,
            },
        );
        Self {
            providers,
            default_provider: ProviderKind::Ollama,
            fallback_chain: vec![ProviderKind::Ollama, ProviderKind::LmStudio],
            max_retries: 2,
            base_backoff_ms: 150,
            timeout_secs: 60,
        }
    }
}

impl RouterConfig {
    /// Builds router configuration from environment variables with safe local defaults.
    pub fn from_env() -> Self {
        let mut cfg = Self::default();

        if let Ok(url) = env::var("OLLAMA_HOST").or_else(|_| env::var("LUBARCHY_OLLAMA_URL"))
            && let Some(entry) = cfg.providers.get_mut(&ProviderKind::Ollama)
        {
            entry.base_url = trim_v1_suffix(&url);
        }
        if let Ok(model) = env::var("LUBARCHY_OLLAMA_MODEL")
            && let Some(entry) = cfg.providers.get_mut(&ProviderKind::Ollama)
        {
            entry.model = model;
        }

        if let Ok(url) = env::var("LUBARCHY_LMSTUDIO_URL")
            && let Some(entry) = cfg.providers.get_mut(&ProviderKind::LmStudio)
        {
            entry.base_url = trim_v1_suffix(&url);
        }
        if let Ok(model) = env::var("LUBARCHY_LMSTUDIO_MODEL")
            && let Some(entry) = cfg.providers.get_mut(&ProviderKind::LmStudio)
        {
            entry.model = model;
        }

        if let Ok(key) = env::var("LUBARCHY_GOOGLE_API_KEY")
            && !key.trim().is_empty()
        {
            cfg.providers.insert(
                ProviderKind::GoogleGenAi,
                ProviderConfig {
                    base_url: env::var("LUBARCHY_GOOGLE_URL").unwrap_or_else(|_| {
                        "https://generativelanguage.googleapis.com".to_owned()
                    }),
                    model: env::var("LUBARCHY_GOOGLE_MODEL")
                        .unwrap_or_else(|_| "default".to_owned()),
                    api_key: Some(key),
                },
            );
        }

        if let Ok(key) = env::var("LUBARCHY_ANTHROPIC_API_KEY")
            && !key.trim().is_empty()
        {
            cfg.providers.insert(
                ProviderKind::AnthropicCompat,
                ProviderConfig {
                    base_url: env::var("LUBARCHY_ANTHROPIC_URL")
                        .unwrap_or_else(|_| "https://api.anthropic.com".to_owned()),
                    model: env::var("LUBARCHY_ANTHROPIC_MODEL")
                        .unwrap_or_else(|_| "default".to_owned()),
                    api_key: Some(key),
                },
            );
        }

        if let Ok(key) = env::var("LUBARCHY_OPENAI_API_KEY")
            && !key.trim().is_empty()
        {
            cfg.providers.insert(
                ProviderKind::OpenAiCompat,
                ProviderConfig {
                    base_url: env::var("LUBARCHY_OPENAI_URL")
                        .unwrap_or_else(|_| "https://api.openai.com".to_owned()),
                    model: env::var("LUBARCHY_OPENAI_MODEL")
                        .unwrap_or_else(|_| "default".to_owned()),
                    api_key: Some(key),
                },
            );
        }

        if let Ok(raw) = env::var("LUBARCHY_AI_PROVIDER")
            && let Ok(kind) = ProviderKind::from_str(&raw)
        {
            cfg.default_provider = kind;
        }

        if let Ok(raw) = env::var("LUBARCHY_AI_FALLBACK") {
            let parsed: Vec<ProviderKind> = raw
                .split(',')
                .filter_map(|item| ProviderKind::from_str(item).ok())
                .collect();
            if !parsed.is_empty() {
                cfg.fallback_chain = parsed;
            }
        } else {
            let mut chain = Vec::new();
            for p in [
                cfg.default_provider,
                ProviderKind::GoogleGenAi,
                ProviderKind::AnthropicCompat,
                ProviderKind::OpenAiCompat,
                ProviderKind::Ollama,
                ProviderKind::LmStudio,
            ] {
                if cfg.providers.contains_key(&p) && !chain.contains(&p) {
                    chain.push(p);
                }
            }
            if !chain.is_empty() {
                cfg.fallback_chain = chain;
            }
        }

        if let Ok(v) = env::var("LUBARCHY_AI_MAX_RETRIES")
            && let Ok(n) = v.parse::<u32>()
        {
            cfg.max_retries = n;
        }

        if let Ok(v) = env::var("LUBARCHY_AI_TIMEOUT_SECS")
            && let Ok(n) = v.parse::<u64>()
        {
            cfg.timeout_secs = n;
        }

        cfg
    }
}

fn trim_v1_suffix(url: &str) -> String {
    let trimmed = url.trim().trim_end_matches('/');
    trimmed
        .strip_suffix("/v1")
        .unwrap_or(trimmed)
        .to_owned()
}
