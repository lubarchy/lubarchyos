# `Lubarchy.Sdk` (.NET)

Typed C# .NET 8 client library for the local `lubarchy-core` HTTP IPC daemon (default base URL `http://127.0.0.1:7777`).

## Endpoints Covered

| Method | Route | SDK Method |
| --- | --- | --- |
| `GET` | `/health` | `GetHealthAsync` |
| `GET` | `/v1/system/info` | `GetSystemInfoAsync` |
| `POST` | `/v1/system/snapshot` | `CreateSnapshotAsync` |
| `POST` | `/v1/system/update` | `UpdateSystemAsync` |
| `GET` | `/v1/wm/status` | `GetWmStatusAsync` |
| `GET` | `/v1/wm/themes` | `GetThemesAsync` |
| `POST` | `/v1/wm/themes/apply` | `ApplyThemeAsync` |
| `GET` | `/v1/wm/widgets` | `GetWidgetsAsync` |
| `POST` | `/v1/wm/widgets/{id}/enable` | `EnableWidgetAsync` |
| `POST` | `/v1/wm/widgets/{id}/disable` | `DisableWidgetAsync` |
| `POST` | `/v1/wm/widgets/{id}/rollback` | `RollbackWidgetAsync` |
| `POST` | `/v1/wm/reload` | `ReloadWmAsync` |
| `POST` | `/v1/chat/completions` | `CreateChatCompletionAsync` |

## Usage

### Direct instantiation

```csharp
using Lubarchy.Sdk;

using var client = new LubarchyClient(new LubarchyClientOptions
{
    BaseUrl = "http://127.0.0.1:7777",
    Timeout = TimeSpan.FromSeconds(30),
});

var health = await client.GetHealthAsync();
var info = await client.GetSystemInfoAsync();
var reply = await client.CreateChatCompletionAsync(new ChatRequest(
    Messages: [ChatMessage.User("Summarize system status")],
    Provider: ProviderKind.OpenAiCompat));
```

### Dependency injection

Uses only `Microsoft.Extensions.DependencyInjection.Abstractions` and registers `LubarchyClientOptions` plus a singleton `LubarchyClient`:

```csharp
using Lubarchy.Sdk;
using Microsoft.Extensions.DependencyInjection;

var services = new ServiceCollection();
services.AddLubarchyClient(options =>
{
    options.BaseUrl = "http://127.0.0.1:7777";
    options.Timeout = TimeSpan.FromSeconds(30);
});

using var provider = services.BuildServiceProvider();
var client = provider.GetRequiredService<LubarchyClient>();
var status = await client.GetWmStatusAsync();
```

### Error handling

Non-success HTTP responses and invalid JSON payloads throw `LubarchyException` with `StatusCode` and `ResponseBody`. When the daemon returns `{"error":"..."}`, the error text is used as `LubarchyException.Message`.

## Build, Test, and Pack

> Requires the **.NET 8 SDK** (`dotnet`).

```bash
dotnet build Lubarchy.Sdk/Lubarchy.Sdk.csproj
dotnet test Lubarchy.Sdk.Tests/Lubarchy.Sdk.Tests.csproj
dotnet pack Lubarchy.Sdk/Lubarchy.Sdk.csproj -c Release -o ./artifacts
```
