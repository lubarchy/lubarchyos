use std::env;

const DEFAULT_CORE_URL: &str = "http://127.0.0.1:7777";

fn main() {
    let core_url = env::var("LUBARCHY_CORE_URL").unwrap_or_else(|_| DEFAULT_CORE_URL.to_owned());
    let ai_provider = env::var("LUBARCHY_AI_PROVIDER").unwrap_or_else(|_| "ollama".to_owned());

    println!("__PROJECT_NAME__ connected config:");
    println!("  LUBARCHY_CORE_URL={core_url}");
    println!("  LUBARCHY_AI_PROVIDER={ai_provider}");
    println!("  SDK: lubarchy-sdk");
}
