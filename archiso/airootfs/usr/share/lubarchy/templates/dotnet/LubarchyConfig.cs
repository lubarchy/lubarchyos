// Lubarchy configuration for __PROJECT_NAME__.
// Pair with Lubarchy.Sdk to talk to the local lubarchy-core HTTP IPC service.

namespace __DOTNET_NAMESPACE__;

public sealed class LubarchyConfig
{
    public const string SectionName = "Lubarchy";
    public const string DefaultCoreUrl = "http://127.0.0.1:7777";

    public string CoreUrl { get; set; } = DefaultCoreUrl;
    public string AiProvider { get; set; } = "ollama";

    public static LubarchyConfig FromEnvironment() => new()
    {
        CoreUrl = Environment.GetEnvironmentVariable("LUBARCHY_CORE_URL") ?? DefaultCoreUrl,
        AiProvider = Environment.GetEnvironmentVariable("LUBARCHY_AI_PROVIDER") ?? "ollama",
    };
}
