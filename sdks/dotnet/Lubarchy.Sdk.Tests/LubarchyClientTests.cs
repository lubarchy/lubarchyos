using System.Net;
using System.Text;
using System.Text.Json;
using Microsoft.Extensions.DependencyInjection;
using Xunit;

namespace Lubarchy.Sdk.Tests;

public sealed class LubarchyClientTests
{
    private const string DefaultBase = "http://127.0.0.1:7777";

    [Fact]
    public async Task GetHealthAsync_HitsHealthRouteAndParsesResponse()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.OK,
            """{"status":"ok","version":"0.1.0","service":"lubarchy-core"}""");
        using var client = CreateClient(handler);

        var health = await client.GetHealthAsync();

        Assert.Equal(HttpMethod.Get, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/health", handler.LastUri?.ToString());
        Assert.Equal("ok", health.Status);
        Assert.Equal("0.1.0", health.Version);
        Assert.Equal("lubarchy-core", health.Service);
    }

    [Fact]
    public async Task GetSystemInfoAsync_ParsesSnakeCaseFields()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.OK,
            """{"hostname":"box","kernel":"6.12.0","os_name":"Lubarchy OS","arch":"x86_64","gpu_summary":"AMD Radeon"}""");
        using var client = CreateClient(handler);

        var info = await client.GetSystemInfoAsync();

        Assert.Equal(HttpMethod.Get, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/system/info", handler.LastUri?.ToString());
        Assert.Equal("box", info.Hostname);
        Assert.Equal("6.12.0", info.Kernel);
        Assert.Equal("Lubarchy OS", info.OsName);
        Assert.Equal("x86_64", info.Arch);
        Assert.Equal("AMD Radeon", info.GpuSummary);
    }

    [Fact]
    public async Task CreateSnapshotAsync_SendsExactPayloadAndParsesNullableId()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.OK,
            """{"snapshot_id":null,"backend":"snapper","dry_run":true,"command":"snapper -c root create --print-number --description pre-upgrade"}""");
        using var client = CreateClient(handler);

        var result = await client.CreateSnapshotAsync("pre-upgrade", dryRun: true);

        Assert.Equal(HttpMethod.Post, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/system/snapshot", handler.LastUri?.ToString());
        using var sent = JsonDocument.Parse(handler.LastBody!);
        Assert.Equal("pre-upgrade", sent.RootElement.GetProperty("description").GetString());
        Assert.True(sent.RootElement.GetProperty("dry_run").GetBoolean());

        Assert.Null(result.SnapshotId);
        Assert.Equal("snapper", result.Backend);
        Assert.True(result.DryRun);
        Assert.Contains("pre-upgrade", result.Command);
    }

    [Fact]
    public async Task UpdateSystemAsync_SendsFlagsAndParsesSteps()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.OK,
            """{"steps":[{"tool":"pacman","args":["-Syu"],"executed":false,"exit_code":null}],"exit_code":0}""");
        using var client = CreateClient(handler);

        var report = await client.UpdateSystemAsync(new UpdateRequest(DryRun: true, NoSnapshot: true));

        Assert.Equal(HttpMethod.Post, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/system/update", handler.LastUri?.ToString());
        using var sent = JsonDocument.Parse(handler.LastBody!);
        Assert.True(sent.RootElement.GetProperty("dry_run").GetBoolean());
        Assert.True(sent.RootElement.GetProperty("no_snapshot").GetBoolean());

        var step = Assert.Single(report.Steps);
        Assert.Equal("pacman", step.Tool);
        Assert.Equal(new[] { "-Syu" }, step.Args);
        Assert.False(step.Executed);
        Assert.Null(step.ExitCode);
        Assert.Equal(0, report.ExitCode);
    }

    [Fact]
    public async Task GetWmStatusAsync_ParsesStatusPayload()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.OK,
            """{"compositor":"hyprland","shell":"quickshell","hyprland_running":true,"quickshell_running":false,"active_theme":"midnight"}""");
        using var client = CreateClient(handler);

        var status = await client.GetWmStatusAsync();

        Assert.Equal(HttpMethod.Get, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/wm/status", handler.LastUri?.ToString());
        Assert.Equal("hyprland", status.Compositor);
        Assert.Equal("quickshell", status.Shell);
        Assert.True(status.HyprlandRunning);
        Assert.False(status.QuickshellRunning);
        Assert.Equal("midnight", status.ActiveTheme);
    }

    [Fact]
    public async Task GetThemesAsync_ParsesActiveAndAvailable()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.OK,
            """{"active":"midnight","available":["midnight","slate"]}""");
        using var client = CreateClient(handler);

        var themes = await client.GetThemesAsync();

        Assert.Equal(HttpMethod.Get, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/wm/themes", handler.LastUri?.ToString());
        Assert.Equal("midnight", themes.Active);
        Assert.Equal(new[] { "midnight", "slate" }, themes.Available);
    }

    [Fact]
    public async Task ApplyThemeAsync_SendsExactPayload()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.OK,
            """{"active":"slate","reloaded":false}""");
        using var client = CreateClient(handler);

        var applied = await client.ApplyThemeAsync("slate", noReload: true);

        Assert.Equal(HttpMethod.Post, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/wm/themes/apply", handler.LastUri?.ToString());
        using var sent = JsonDocument.Parse(handler.LastBody!);
        Assert.Equal("slate", sent.RootElement.GetProperty("name").GetString());
        Assert.True(sent.RootElement.GetProperty("no_reload").GetBoolean());

        Assert.Equal("slate", applied.Active);
        Assert.False(applied.Reloaded);
    }

    [Fact]
    public async Task GetWidgetsAsync_ParsesWidgetSourceEnum()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.OK,
            """
            {
              "widgets": [
                {"id":"lubarchy.clock","name":"Clock","version":"0.1.0","kind":"bar-widget","enabled":true,"source":"system","path":"/usr/share/lubarchy/shell/plugins/clock/manifest.json"},
                {"id":"user.custom","name":"Custom","version":"0.2.0","kind":"bar-widget","enabled":false,"source":"user","path":"/home/user/.config/lubarchy/widgets/custom/manifest.json"}
              ]
            }
            """);
        using var client = CreateClient(handler);

        var response = await client.GetWidgetsAsync();

        Assert.Equal(HttpMethod.Get, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/wm/widgets", handler.LastUri?.ToString());
        Assert.Equal(2, response.Widgets.Count);
        Assert.Equal(WidgetSource.System, response.Widgets[0].Source);
        Assert.Equal(WidgetSource.User, response.Widgets[1].Source);
        Assert.False(response.Widgets[1].Enabled);
    }

    [Fact]
    public async Task WidgetLifecycleMethods_HitExpectedRoutesAndEscapeIds()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.OK,
            """{"id":"user.custom","enabled":true,"reloaded":true}""");
        using var client = CreateClient(handler);

        var enabled = await client.EnableWidgetAsync("user.custom");
        Assert.Equal(HttpMethod.Post, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/wm/widgets/user.custom/enable", handler.LastUri?.ToString());
        Assert.True(enabled.Enabled);
        Assert.True(enabled.Reloaded);

        handler.NextBody = """{"id":"user.custom","enabled":false,"reloaded":true}""";
        var disabled = await client.DisableWidgetAsync("user.custom");
        Assert.Equal(HttpMethod.Post, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/wm/widgets/user.custom/disable", handler.LastUri?.ToString());
        Assert.False(disabled.Enabled);

        handler.NextBody = """{"id":"user/weird","restored":true,"backup_used":"/tmp/manifest-1.json"}""";
        var rolledBack = await client.RollbackWidgetAsync("user/weird");
        Assert.Equal(HttpMethod.Post, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/wm/widgets/user%2Fweird/rollback", handler.LastUri?.AbsoluteUri);
        Assert.True(rolledBack.Restored);
        Assert.Equal("/tmp/manifest-1.json", rolledBack.BackupUsed);
    }

    [Fact]
    public async Task ReloadWmAsync_HitsReloadRoute()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.OK,
            """{"hyprland":true,"quickshell":true}""");
        using var client = CreateClient(handler);

        var report = await client.ReloadWmAsync();

        Assert.Equal(HttpMethod.Post, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/wm/reload", handler.LastUri?.ToString());
        Assert.True(report.Hyprland);
        Assert.True(report.Quickshell);
    }

    [Fact]
    public async Task CreateChatCompletionAsync_SerializesEnumsAndOmitsNullOptionals()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.OK,
            """{"provider_used":"google_genai","model":"default-model","content":"hello","fallback_used":false}""");
        using var client = CreateClient(handler);

        var request = new ChatRequest(
            Messages:
            [
                ChatMessage.System("Be concise."),
                ChatMessage.User("Say hello."),
            ],
            Provider: ProviderKind.OpenAiCompat);

        var response = await client.CreateChatCompletionAsync(request);

        Assert.Equal(HttpMethod.Post, handler.LastMethod);
        Assert.Equal($"{DefaultBase}/v1/chat/completions", handler.LastUri?.ToString());

        using var sent = JsonDocument.Parse(handler.LastBody!);
        Assert.Equal("openai_compat", sent.RootElement.GetProperty("provider").GetString());
        Assert.False(sent.RootElement.TryGetProperty("model", out _));
        Assert.False(sent.RootElement.TryGetProperty("temperature", out _));
        Assert.False(sent.RootElement.TryGetProperty("max_tokens", out _));

        var messages = sent.RootElement.GetProperty("messages");
        Assert.Equal(2, messages.GetArrayLength());
        Assert.Equal("system", messages[0].GetProperty("role").GetString());
        Assert.Equal("user", messages[1].GetProperty("role").GetString());

        Assert.Equal(ProviderKind.GoogleGenAi, response.ProviderUsed);
        Assert.Equal("default-model", response.Model);
        Assert.Equal("hello", response.Content);
        Assert.False(response.FallbackUsed);
    }

    [Fact]
    public async Task NonSuccessJsonError_ThrowsLubarchyExceptionWithErrorMessage()
    {
        var handler = new RecordingHandler(
            HttpStatusCode.BadRequest,
            """{"error":"description cannot be empty"}""");
        using var client = CreateClient(handler);

        var ex = await Assert.ThrowsAsync<LubarchyException>(() => client.CreateSnapshotAsync(""));

        Assert.Equal(HttpStatusCode.BadRequest, ex.StatusCode);
        Assert.Equal("description cannot be empty", ex.Message);
        Assert.Equal("""{"error":"description cannot be empty"}""", ex.ResponseBody);
    }

    [Fact]
    public async Task NonSuccessPlainTextError_FallsBackToRawBody()
    {
        var handler = new RecordingHandler(HttpStatusCode.BadGateway, "upstream unavailable");
        using var client = CreateClient(handler);

        var ex = await Assert.ThrowsAsync<LubarchyException>(
            () => client.CreateChatCompletionAsync(new ChatRequest([ChatMessage.User("ping")])));

        Assert.Equal(HttpStatusCode.BadGateway, ex.StatusCode);
        Assert.Equal("upstream unavailable", ex.Message);
    }

    [Fact]
    public async Task InvalidJsonResponse_ThrowsLubarchyException()
    {
        var handler = new RecordingHandler(HttpStatusCode.OK, "{not-json");
        using var client = CreateClient(handler);

        var ex = await Assert.ThrowsAsync<LubarchyException>(() => client.GetHealthAsync());

        Assert.Equal(HttpStatusCode.OK, ex.StatusCode);
        Assert.IsType<JsonException>(ex.InnerException);
    }

    [Fact]
    public async Task WidgetMethod_RejectsBlankId()
    {
        var handler = new RecordingHandler(HttpStatusCode.OK, "{}");
        using var client = CreateClient(handler);

        await Assert.ThrowsAsync<ArgumentException>(() => client.EnableWidgetAsync("   "));
        await Assert.ThrowsAsync<ArgumentException>(() => client.DisableWidgetAsync(""));
        await Assert.ThrowsAsync<ArgumentException>(() => client.RollbackWidgetAsync(" "));
    }

    [Fact]
    public void AddLubarchyClient_RegistersConfiguredOptionsAndClient()
    {
        var services = new ServiceCollection();
        services.AddLubarchyClient(opts =>
        {
            opts.BaseUrl = "http://127.0.0.1:8888";
            opts.Timeout = TimeSpan.FromSeconds(10);
        });

        using var provider = services.BuildServiceProvider();
        var options = provider.GetRequiredService<LubarchyClientOptions>();
        var client = provider.GetRequiredService<LubarchyClient>();

        Assert.Equal("http://127.0.0.1:8888", options.BaseUrl);
        Assert.Equal(TimeSpan.FromSeconds(10), options.Timeout);
        Assert.NotNull(client);
    }

    [Fact]
    public void Options_RejectInvalidBaseUrlAndTimeout()
    {
        var badUrl = new LubarchyClientOptions { BaseUrl = "ftp://127.0.0.1:7777" };
        Assert.Throws<ArgumentException>(() => badUrl.GetBaseUri());

        var badTimeout = new LubarchyClientOptions { Timeout = TimeSpan.Zero };
        Assert.Throws<ArgumentOutOfRangeException>(() => badTimeout.GetBaseUri());
    }

    [Fact]
    public async Task CancelledToken_ThrowsOperationCanceledException()
    {
        var handler = new RecordingHandler(HttpStatusCode.OK, """{"status":"ok","version":"0.1.0","service":"lubarchy-core"}""");
        using var client = CreateClient(handler);
        using var cts = new CancellationTokenSource();
        cts.Cancel();

        await Assert.ThrowsAnyAsync<OperationCanceledException>(() => client.GetHealthAsync(cts.Token));
    }

    private static LubarchyClient CreateClient(HttpMessageHandler handler) =>
        new(new HttpClient(handler), new LubarchyClientOptions { BaseUrl = DefaultBase }, disposeHttpClient: true);

    private sealed class RecordingHandler(HttpStatusCode statusCode, string responseBody) : HttpMessageHandler
    {
        public HttpStatusCode NextStatusCode { get; set; } = statusCode;
        public string NextBody { get; set; } = responseBody;
        public HttpMethod? LastMethod { get; private set; }
        public Uri? LastUri { get; private set; }
        public string? LastBody { get; private set; }

        protected override async Task<HttpResponseMessage> SendAsync(
            HttpRequestMessage request,
            CancellationToken cancellationToken)
        {
            cancellationToken.ThrowIfCancellationRequested();
            LastMethod = request.Method;
            LastUri = request.RequestUri;
            LastBody = request.Content is null
                ? null
                : await request.Content.ReadAsStringAsync(cancellationToken);

            return new HttpResponseMessage(NextStatusCode)
            {
                Content = new StringContent(NextBody, Encoding.UTF8, "application/json"),
            };
        }
    }
}
