# `lubarchy-sdk` (Rust)

Thin async Rust client crate targeting the local `lubarchy-core` HTTP IPC endpoint (`http://127.0.0.1:7777`).

## Usage

Add the crate as a path dependency in your `Cargo.toml`:

```toml
[dependencies]
lubarchy-sdk = { path = "sdks/rust/lubarchy-sdk" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Example:

```rust
use lubarchy_sdk::{ChatMessage, ChatRequest, LubarchyClient, SnapshotRequest};

#[tokio::main]
async fn main() -> lubarchy_sdk::Result<()> {
    let client = LubarchyClient::default_local()?;

    let health = client.health().await?;
    println!("{} {} ({})", health.service, health.version, health.status);

    let info = client.system_info().await?;
    println!("host={} kernel={}", info.hostname, info.kernel);

    let snap = client
        .system_snapshot(&SnapshotRequest {
            description: "pre-change".to_owned(),
            dry_run: true,
        })
        .await?;
    println!("planned={}", snap.command);

    let reply = client
        .chat_completions(&ChatRequest::new(vec![ChatMessage::user("Status check")]))
        .await?;
    println!("{}: {}", reply.provider_used, reply.content);

    Ok(())
}
```
