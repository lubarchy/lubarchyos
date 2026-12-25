using System.Net.Http.Json;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace Lubarchy.Sdk;

/// <summary>
/// Typed asynchronous client for the local <c>lubarchy-core</c> HTTP IPC daemon.
/// </summary>
public sealed class LubarchyClient : IDisposable
{
    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        PropertyNameCaseInsensitive = true,
        DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull,
    };

    private readonly HttpClient _httpClient;
    private readonly Uri _baseUri;
    private readonly bool _disposeHttpClient;
    private bool _disposed;

    /// <summary>
    /// Initializes a new instance of <see cref="LubarchyClient"/> that owns its underlying <see cref="HttpClient"/>.
    /// </summary>
    /// <param name="options">Optional client configuration; defaults to <see cref="LubarchyClientOptions.DefaultBaseUrl"/>.</param>
    public LubarchyClient(LubarchyClientOptions? options = null)
    {
        var resolvedOptions = options ?? new LubarchyClientOptions();
        _baseUri = resolvedOptions.GetBaseUri();
        _httpClient = new HttpClient
        {
            BaseAddress = _baseUri,
            Timeout = resolvedOptions.Timeout,
        };
        _disposeHttpClient = true;
    }

    /// <summary>
    /// Initializes a new instance of <see cref="LubarchyClient"/> using a caller-supplied <see cref="HttpClient"/>.
    /// </summary>
    /// <param name="httpClient">HTTP client used to execute requests. Not modified by this constructor.</param>
    /// <param name="options">Optional client configuration. When omitted, <paramref name="httpClient"/>'s <see cref="HttpClient.BaseAddress"/> is used if set.</param>
    /// <param name="disposeHttpClient">Whether <see cref="Dispose"/> should dispose <paramref name="httpClient"/>.</param>
    public LubarchyClient(
        HttpClient httpClient,
        LubarchyClientOptions? options = null,
        bool disposeHttpClient = false)
    {
        ArgumentNullException.ThrowIfNull(httpClient);

        _httpClient = httpClient;
        _baseUri = options is not null
            ? options.GetBaseUri()
            : httpClient.BaseAddress is not null
                ? LubarchyClientOptions.NormalizeTrailingSlash(httpClient.BaseAddress)
                : new LubarchyClientOptions().GetBaseUri();
        _disposeHttpClient = disposeHttpClient;
    }

    /// <summary>
    /// Queries <c>GET /health</c> to verify that the daemon is reachable.
    /// </summary>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Daemon health status payload.</returns>
    public Task<HealthResponse> GetHealthAsync(CancellationToken cancellationToken = default) =>
        SendAsync<HealthResponse>(HttpMethod.Get, "health", body: null, cancellationToken);

    /// <summary>
    /// Queries <c>GET /v1/system/info</c> for read-only host metadata.
    /// </summary>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Host system metadata.</returns>
    public Task<SystemInfo> GetSystemInfoAsync(CancellationToken cancellationToken = default) =>
        SendAsync<SystemInfo>(HttpMethod.Get, "v1/system/info", body: null, cancellationToken);

    /// <summary>
    /// Invokes <c>POST /v1/system/snapshot</c> to create or preview a system snapshot.
    /// </summary>
    /// <param name="request">Snapshot request parameters.</param>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Snapshot creation or dry-run result.</returns>
    public Task<SnapshotResult> CreateSnapshotAsync(
        SnapshotRequest request,
        CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(request);
        return SendAsync<SnapshotResult>(HttpMethod.Post, "v1/system/snapshot", request, cancellationToken);
    }

    /// <summary>
    /// Invokes <c>POST /v1/system/snapshot</c> to create or preview a system snapshot.
    /// </summary>
    /// <param name="description">Human-readable snapshot description.</param>
    /// <param name="dryRun">When <c>true</c>, previews the command without creating a snapshot.</param>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Snapshot creation or dry-run result.</returns>
    public Task<SnapshotResult> CreateSnapshotAsync(
        string description,
        bool dryRun = false,
        CancellationToken cancellationToken = default) =>
        CreateSnapshotAsync(new SnapshotRequest(description, dryRun), cancellationToken);

    /// <summary>
    /// Invokes <c>POST /v1/system/update</c> to run or preview a unified system update.
    /// </summary>
    /// <param name="request">Optional update options; defaults to executing with a snapshot.</param>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Planned or executed update report.</returns>
    public Task<UpdateReport> UpdateSystemAsync(
        UpdateRequest? request = null,
        CancellationToken cancellationToken = default) =>
        SendAsync<UpdateReport>(HttpMethod.Post, "v1/system/update", request ?? new UpdateRequest(), cancellationToken);

    /// <summary>
    /// Queries <c>GET /v1/wm/status</c> for live compositor and shell status.
    /// </summary>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Live desktop status snapshot.</returns>
    public Task<WmStatus> GetWmStatusAsync(CancellationToken cancellationToken = default) =>
        SendAsync<WmStatus>(HttpMethod.Get, "v1/wm/status", body: null, cancellationToken);

    /// <summary>
    /// Queries <c>GET /v1/wm/themes</c> to list installed themes and the active theme.
    /// </summary>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Theme listing payload.</returns>
    public Task<ThemesListResponse> GetThemesAsync(CancellationToken cancellationToken = default) =>
        SendAsync<ThemesListResponse>(HttpMethod.Get, "v1/wm/themes", body: null, cancellationToken);

    /// <summary>
    /// Invokes <c>POST /v1/wm/themes/apply</c> to switch the active theme.
    /// </summary>
    /// <param name="request">Theme application request.</param>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Applied theme result.</returns>
    public Task<ApplyThemeResponse> ApplyThemeAsync(
        ApplyThemeRequest request,
        CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(request);
        return SendAsync<ApplyThemeResponse>(HttpMethod.Post, "v1/wm/themes/apply", request, cancellationToken);
    }

    /// <summary>
    /// Invokes <c>POST /v1/wm/themes/apply</c> to switch the active theme.
    /// </summary>
    /// <param name="name">Name of the theme to apply.</param>
    /// <param name="noReload">When <c>true</c>, skips reloading the compositor.</param>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Applied theme result.</returns>
    public Task<ApplyThemeResponse> ApplyThemeAsync(
        string name,
        bool noReload = false,
        CancellationToken cancellationToken = default) =>
        ApplyThemeAsync(new ApplyThemeRequest(name, noReload), cancellationToken);

    /// <summary>
    /// Queries <c>GET /v1/wm/widgets</c> to list discovered desktop widgets.
    /// </summary>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Widget listing payload.</returns>
    public Task<WidgetsListResponse> GetWidgetsAsync(CancellationToken cancellationToken = default) =>
        SendAsync<WidgetsListResponse>(HttpMethod.Get, "v1/wm/widgets", body: null, cancellationToken);

    /// <summary>
    /// Invokes <c>POST /v1/wm/widgets/{id}/enable</c> to enable a user widget.
    /// </summary>
    /// <param name="id">Widget identifier.</param>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Updated widget state and reload status.</returns>
    public Task<WidgetToggleResponse> EnableWidgetAsync(
        string id,
        CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(id);
        return SendAsync<WidgetToggleResponse>(
            HttpMethod.Post,
            $"v1/wm/widgets/{Uri.EscapeDataString(id)}/enable",
            body: null,
            cancellationToken);
    }

    /// <summary>
    /// Invokes <c>POST /v1/wm/widgets/{id}/disable</c> to disable a user widget.
    /// </summary>
    /// <param name="id">Widget identifier.</param>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Updated widget state and reload status.</returns>
    public Task<WidgetToggleResponse> DisableWidgetAsync(
        string id,
        CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(id);
        return SendAsync<WidgetToggleResponse>(
            HttpMethod.Post,
            $"v1/wm/widgets/{Uri.EscapeDataString(id)}/disable",
            body: null,
            cancellationToken);
    }

    /// <summary>
    /// Invokes <c>POST /v1/wm/widgets/{id}/rollback</c> to restore a user widget manifest from backup.
    /// </summary>
    /// <param name="id">Widget identifier.</param>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Rollback result describing the backup restored.</returns>
    public Task<WidgetRollbackResponse> RollbackWidgetAsync(
        string id,
        CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(id);
        return SendAsync<WidgetRollbackResponse>(
            HttpMethod.Post,
            $"v1/wm/widgets/{Uri.EscapeDataString(id)}/rollback",
            body: null,
            cancellationToken);
    }

    /// <summary>
    /// Invokes <c>POST /v1/wm/reload</c> to reload the desktop compositor.
    /// </summary>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Reload outcome report.</returns>
    public Task<ReloadReport> ReloadWmAsync(CancellationToken cancellationToken = default) =>
        SendAsync<ReloadReport>(HttpMethod.Post, "v1/wm/reload", body: null, cancellationToken);

    /// <summary>
    /// Invokes <c>POST /v1/chat/completions</c> to execute a provider-agnostic chat completion.
    /// </summary>
    /// <param name="request">Chat completion request payload.</param>
    /// <param name="cancellationToken">Token used to cancel the request.</param>
    /// <returns>Completion response payload.</returns>
    public Task<ChatResponse> CreateChatCompletionAsync(
        ChatRequest request,
        CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(request);
        return SendAsync<ChatResponse>(HttpMethod.Post, "v1/chat/completions", request, cancellationToken);
    }

    /// <inheritdoc />
    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        _disposed = true;
        if (_disposeHttpClient)
        {
            _httpClient.Dispose();
        }
    }

    private async Task<TResponse> SendAsync<TResponse>(
        HttpMethod method,
        string relativePath,
        object? body,
        CancellationToken cancellationToken)
    {
        ObjectDisposedException.ThrowIf(_disposed, this);

        var requestUri = new Uri(_baseUri, relativePath);
        using var request = new HttpRequestMessage(method, requestUri);
        if (body is not null)
        {
            request.Content = JsonContent.Create(body, options: JsonOptions);
        }

        using var response = await _httpClient
            .SendAsync(request, HttpCompletionOption.ResponseHeadersRead, cancellationToken)
            .ConfigureAwait(false);

        if (!response.IsSuccessStatusCode)
        {
            var rawBody = await response.Content.ReadAsStringAsync(cancellationToken).ConfigureAwait(false);
            var message = ExtractErrorMessage(rawBody, response);
            throw new LubarchyException(
                message,
                response.StatusCode,
                string.IsNullOrEmpty(rawBody) ? null : rawBody);
        }

        try
        {
            var result = await response.Content
                .ReadFromJsonAsync<TResponse>(JsonOptions, cancellationToken)
                .ConfigureAwait(false);

            if (result is null)
            {
                throw new LubarchyException(
                    $"Daemon returned an empty JSON response for '{method.Method} {relativePath}'.",
                    response.StatusCode);
            }

            return result;
        }
        catch (JsonException ex)
        {
            throw new LubarchyException(
                $"Failed to deserialize response from '{method.Method} {relativePath}'.",
                response.StatusCode,
                innerException: ex);
        }
    }

    private static string ExtractErrorMessage(string rawBody, HttpResponseMessage response)
    {
        if (!string.IsNullOrWhiteSpace(rawBody))
        {
            try
            {
                var payload = JsonSerializer.Deserialize<ErrorPayload>(rawBody, JsonOptions);
                if (!string.IsNullOrWhiteSpace(payload?.Error))
                {
                    return payload.Error;
                }
            }
            catch (JsonException)
            {
                // Fall back to raw response text when the daemon does not return JSON.
            }

            return rawBody.Trim();
        }

        return $"HTTP {(int)response.StatusCode} ({response.ReasonPhrase ?? "Error"})";
    }
}
