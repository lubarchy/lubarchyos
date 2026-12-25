using System.Text.Json;
using System.Text.Json.Serialization;

namespace Lubarchy.Sdk;

/// <summary>
/// Supported inference provider protocols exposed by <c>lubarchy-core</c>.
/// </summary>
[JsonConverter(typeof(ProviderKindJsonConverter))]
public enum ProviderKind
{
    /// <summary>Google generative AI protocol (<c>google_genai</c>).</summary>
    GoogleGenAi,

    /// <summary>Anthropic-compatible messages protocol (<c>anthropic_compat</c>).</summary>
    AnthropicCompat,

    /// <summary>OpenAI-compatible chat completions protocol (<c>openai_compat</c>).</summary>
    OpenAiCompat,

    /// <summary>Local Ollama server (<c>ollama</c>).</summary>
    Ollama,

    /// <summary>Local LM Studio server (<c>lm_studio</c>).</summary>
    LmStudio,
}

/// <summary>
/// Conversation message role used in chat completion requests.
/// </summary>
[JsonConverter(typeof(RoleJsonConverter))]
public enum Role
{
    /// <summary>System instruction message (<c>system</c>).</summary>
    System,

    /// <summary>User prompt message (<c>user</c>).</summary>
    User,

    /// <summary>Assistant reply message (<c>assistant</c>).</summary>
    Assistant,
}

/// <summary>
/// Origin directory classification for a discovered desktop widget.
/// </summary>
[JsonConverter(typeof(WidgetSourceJsonConverter))]
public enum WidgetSource
{
    /// <summary>Read-only system plugin (<c>system</c>).</summary>
    System,

    /// <summary>Writable user plugin (<c>user</c>).</summary>
    User,
}

/// <summary>
/// Response payload returned by <c>GET /health</c>.
/// </summary>
/// <param name="Status">Health status indicator (for example, <c>ok</c>).</param>
/// <param name="Version">Daemon semantic version string.</param>
/// <param name="Service">Service identifier (for example, <c>lubarchy-core</c>).</param>
public sealed record HealthResponse(
    [property: JsonPropertyName("status")] string Status,
    [property: JsonPropertyName("version")] string Version,
    [property: JsonPropertyName("service")] string Service);

/// <summary>
/// Host system metadata returned by <c>GET /v1/system/info</c>.
/// </summary>
/// <param name="Hostname">Host machine name.</param>
/// <param name="Kernel">Running kernel release string.</param>
/// <param name="OsName">Operating system display name.</param>
/// <param name="Arch">CPU architecture identifier.</param>
/// <param name="GpuSummary">Detected GPU controller summary line.</param>
public sealed record SystemInfo(
    [property: JsonPropertyName("hostname")] string Hostname,
    [property: JsonPropertyName("kernel")] string Kernel,
    [property: JsonPropertyName("os_name")] string OsName,
    [property: JsonPropertyName("arch")] string Arch,
    [property: JsonPropertyName("gpu_summary")] string GpuSummary);

/// <summary>
/// Request payload sent to <c>POST /v1/system/snapshot</c>.
/// </summary>
/// <param name="Description">Human-readable snapshot description.</param>
/// <param name="DryRun">When <c>true</c>, returns the planned command without creating a snapshot.</param>
public sealed record SnapshotRequest(
    [property: JsonPropertyName("description")] string Description,
    [property: JsonPropertyName("dry_run")] bool DryRun = false);

/// <summary>
/// Response payload returned by <c>POST /v1/system/snapshot</c>.
/// </summary>
/// <param name="SnapshotId">Created snapshot identifier, or <c>null</c> during a dry run.</param>
/// <param name="Backend">Snapshot backend name (for example, <c>snapper</c>).</param>
/// <param name="DryRun">Whether the operation was executed in dry-run mode.</param>
/// <param name="Command">Command executed or previewed by the daemon.</param>
public sealed record SnapshotResult(
    [property: JsonPropertyName("snapshot_id")] string? SnapshotId,
    [property: JsonPropertyName("backend")] string Backend,
    [property: JsonPropertyName("dry_run")] bool DryRun,
    [property: JsonPropertyName("command")] string Command);

/// <summary>
/// Request payload sent to <c>POST /v1/system/update</c>.
/// </summary>
/// <param name="DryRun">When <c>true</c>, returns the update plan without executing commands.</param>
/// <param name="NoSnapshot">When <c>true</c>, skips creating a pre-update snapshot.</param>
public sealed record UpdateRequest(
    [property: JsonPropertyName("dry_run")] bool DryRun = false,
    [property: JsonPropertyName("no_snapshot")] bool NoSnapshot = false);

/// <summary>
/// Single planned or executed step within an <see cref="UpdateReport"/>.
/// </summary>
/// <param name="Tool">Executable or updater name.</param>
/// <param name="Args">Command-line arguments passed to the tool.</param>
/// <param name="Executed">Whether the step was actually executed.</param>
/// <param name="ExitCode">Process exit code when executed, otherwise <c>null</c>.</param>
public sealed record UpdateStep(
    [property: JsonPropertyName("tool")] string Tool,
    [property: JsonPropertyName("args")] IReadOnlyList<string> Args,
    [property: JsonPropertyName("executed")] bool Executed,
    [property: JsonPropertyName("exit_code")] int? ExitCode);

/// <summary>
/// Response payload returned by <c>POST /v1/system/update</c>.
/// </summary>
/// <param name="Steps">Ordered list of planned or executed update steps.</param>
/// <param name="ExitCode">Overall update exit code.</param>
public sealed record UpdateReport(
    [property: JsonPropertyName("steps")] IReadOnlyList<UpdateStep> Steps,
    [property: JsonPropertyName("exit_code")] int ExitCode);

/// <summary>
/// Desktop compositor and shell status returned by <c>GET /v1/wm/status</c>.
/// </summary>
/// <param name="Compositor">Active compositor identifier.</param>
/// <param name="Shell">Active desktop shell identifier.</param>
/// <param name="HyprlandRunning">Whether Hyprland IPC is currently reachable.</param>
/// <param name="QuickshellRunning">Whether the Quickshell process is currently running.</param>
/// <param name="ActiveTheme">Name of the currently active theme.</param>
public sealed record WmStatus(
    [property: JsonPropertyName("compositor")] string Compositor,
    [property: JsonPropertyName("shell")] string Shell,
    [property: JsonPropertyName("hyprland_running")] bool HyprlandRunning,
    [property: JsonPropertyName("quickshell_running")] bool QuickshellRunning,
    [property: JsonPropertyName("active_theme")] string ActiveTheme);

/// <summary>
/// Theme listing returned by <c>GET /v1/wm/themes</c>.
/// </summary>
/// <param name="Active">Name of the currently active theme.</param>
/// <param name="Available">Available theme names discovered by the daemon.</param>
public sealed record ThemesListResponse(
    [property: JsonPropertyName("active")] string Active,
    [property: JsonPropertyName("available")] IReadOnlyList<string> Available);

/// <summary>
/// Request payload sent to <c>POST /v1/wm/themes/apply</c>.
/// </summary>
/// <param name="Name">Name of the theme to apply.</param>
/// <param name="NoReload">When <c>true</c>, writes theme assets without triggering a compositor reload.</param>
public sealed record ApplyThemeRequest(
    [property: JsonPropertyName("name")] string Name,
    [property: JsonPropertyName("no_reload")] bool NoReload = false);

/// <summary>
/// Response payload returned by <c>POST /v1/wm/themes/apply</c>.
/// </summary>
/// <param name="Active">Name of the newly active theme.</param>
/// <param name="Reloaded">Whether the compositor was reloaded after applying the theme.</param>
public sealed record ApplyThemeResponse(
    [property: JsonPropertyName("active")] string Active,
    [property: JsonPropertyName("reloaded")] bool Reloaded);

/// <summary>
/// Discovered desktop widget metadata entry.
/// </summary>
/// <param name="Id">Unique widget identifier.</param>
/// <param name="Name">Display name of the widget.</param>
/// <param name="Version">Widget semantic version string.</param>
/// <param name="Kind">Widget type or slot category.</param>
/// <param name="Enabled">Whether the widget is currently enabled.</param>
/// <param name="Source">Whether the widget originates from a system or user directory.</param>
/// <param name="Path">Filesystem path to the widget manifest.</param>
public sealed record WidgetEntry(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("name")] string Name,
    [property: JsonPropertyName("version")] string Version,
    [property: JsonPropertyName("kind")] string Kind,
    [property: JsonPropertyName("enabled")] bool Enabled,
    [property: JsonPropertyName("source")] WidgetSource Source,
    [property: JsonPropertyName("path")] string Path);

/// <summary>
/// Widget listing returned by <c>GET /v1/wm/widgets</c>.
/// </summary>
/// <param name="Widgets">List of discovered widgets.</param>
public sealed record WidgetsListResponse(
    [property: JsonPropertyName("widgets")] IReadOnlyList<WidgetEntry> Widgets);

/// <summary>
/// Response payload returned by widget enable and disable endpoints.
/// </summary>
/// <param name="Id">Identifier of the updated widget.</param>
/// <param name="Enabled">Resulting enabled state of the widget.</param>
/// <param name="Reloaded">Whether the compositor was reloaded after updating the widget.</param>
public sealed record WidgetToggleResponse(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("enabled")] bool Enabled,
    [property: JsonPropertyName("reloaded")] bool Reloaded);

/// <summary>
/// Response payload returned by <c>POST /v1/wm/widgets/{id}/rollback</c>.
/// </summary>
/// <param name="Id">Identifier of the rolled-back widget.</param>
/// <param name="Restored">Whether the widget manifest was restored from backup.</param>
/// <param name="BackupUsed">Filesystem path of the backup file applied.</param>
public sealed record WidgetRollbackResponse(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("restored")] bool Restored,
    [property: JsonPropertyName("backup_used")] string BackupUsed);

/// <summary>
/// Reload outcome returned by <c>POST /v1/wm/reload</c>.
/// </summary>
/// <param name="Hyprland">Whether Hyprland reloaded successfully.</param>
/// <param name="Quickshell">Whether Quickshell is running after the reload request.</param>
public sealed record ReloadReport(
    [property: JsonPropertyName("hyprland")] bool Hyprland,
    [property: JsonPropertyName("quickshell")] bool Quickshell);

/// <summary>
/// Single chat message in a completion request.
/// </summary>
/// <param name="Role">Message author role.</param>
/// <param name="Content">Plain-text message content.</param>
public sealed record ChatMessage(
    [property: JsonPropertyName("role")] Role Role,
    [property: JsonPropertyName("content")] string Content)
{
    /// <summary>Creates a message with <see cref="Role.System"/>.</summary>
    /// <param name="content">System prompt text.</param>
    /// <returns>A new system <see cref="ChatMessage"/>.</returns>
    public static ChatMessage System(string content) => new(Role.System, content);

    /// <summary>Creates a message with <see cref="Role.User"/>.</summary>
    /// <param name="content">User prompt text.</param>
    /// <returns>A new user <see cref="ChatMessage"/>.</returns>
    public static ChatMessage User(string content) => new(Role.User, content);

    /// <summary>Creates a message with <see cref="Role.Assistant"/>.</summary>
    /// <param name="content">Assistant response text.</param>
    /// <returns>A new assistant <see cref="ChatMessage"/>.</returns>
    public static ChatMessage Assistant(string content) => new(Role.Assistant, content);
}

/// <summary>
/// Request payload sent to <c>POST /v1/chat/completions</c>.
/// </summary>
/// <param name="Messages">Ordered conversation messages.</param>
/// <param name="Provider">Optional preferred inference provider.</param>
/// <param name="Model">Optional model identifier overriding the provider default.</param>
/// <param name="Temperature">Optional sampling temperature.</param>
/// <param name="MaxTokens">Optional maximum number of output tokens.</param>
public sealed record ChatRequest(
    [property: JsonPropertyName("messages")] IReadOnlyList<ChatMessage> Messages,
    [property: JsonPropertyName("provider"), JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)] ProviderKind? Provider = null,
    [property: JsonPropertyName("model"), JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)] string? Model = null,
    [property: JsonPropertyName("temperature"), JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)] float? Temperature = null,
    [property: JsonPropertyName("max_tokens"), JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)] uint? MaxTokens = null);

/// <summary>
/// Response payload returned by <c>POST /v1/chat/completions</c>.
/// </summary>
/// <param name="ProviderUsed">Provider that fulfilled the completion request.</param>
/// <param name="Model">Model name reported by the provider.</param>
/// <param name="Content">Generated completion text.</param>
/// <param name="FallbackUsed">Whether the router fell back from the preferred provider.</param>
public sealed record ChatResponse(
    [property: JsonPropertyName("provider_used")] ProviderKind ProviderUsed,
    [property: JsonPropertyName("model")] string Model,
    [property: JsonPropertyName("content")] string Content,
    [property: JsonPropertyName("fallback_used")] bool FallbackUsed);

internal sealed record ErrorPayload(
    [property: JsonPropertyName("error")] string? Error);

internal sealed class ProviderKindJsonConverter : JsonConverter<ProviderKind>
{
    public override ProviderKind Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
    {
        var value = reader.GetString();
        return value switch
        {
            "google_genai" => ProviderKind.GoogleGenAi,
            "anthropic_compat" => ProviderKind.AnthropicCompat,
            "openai_compat" => ProviderKind.OpenAiCompat,
            "ollama" => ProviderKind.Ollama,
            "lm_studio" => ProviderKind.LmStudio,
            _ => throw new JsonException($"Unknown ProviderKind value '{value}'."),
        };
    }

    public override void Write(Utf8JsonWriter writer, ProviderKind value, JsonSerializerOptions options)
    {
        var text = value switch
        {
            ProviderKind.GoogleGenAi => "google_genai",
            ProviderKind.AnthropicCompat => "anthropic_compat",
            ProviderKind.OpenAiCompat => "openai_compat",
            ProviderKind.Ollama => "ollama",
            ProviderKind.LmStudio => "lm_studio",
            _ => throw new JsonException($"Unsupported ProviderKind value '{value}'."),
        };
        writer.WriteStringValue(text);
    }
}

internal sealed class RoleJsonConverter : JsonConverter<Role>
{
    public override Role Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
    {
        var value = reader.GetString();
        return value switch
        {
            "system" => Role.System,
            "user" => Role.User,
            "assistant" => Role.Assistant,
            _ => throw new JsonException($"Unknown Role value '{value}'."),
        };
    }

    public override void Write(Utf8JsonWriter writer, Role value, JsonSerializerOptions options)
    {
        var text = value switch
        {
            Role.System => "system",
            Role.User => "user",
            Role.Assistant => "assistant",
            _ => throw new JsonException($"Unsupported Role value '{value}'."),
        };
        writer.WriteStringValue(text);
    }
}

internal sealed class WidgetSourceJsonConverter : JsonConverter<WidgetSource>
{
    public override WidgetSource Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
    {
        var value = reader.GetString();
        return value switch
        {
            "system" => WidgetSource.System,
            "user" => WidgetSource.User,
            _ => throw new JsonException($"Unknown WidgetSource value '{value}'."),
        };
    }

    public override void Write(Utf8JsonWriter writer, WidgetSource value, JsonSerializerOptions options)
    {
        var text = value switch
        {
            WidgetSource.System => "system",
            WidgetSource.User => "user",
            _ => throw new JsonException($"Unsupported WidgetSource value '{value}'."),
        };
        writer.WriteStringValue(text);
    }
}
