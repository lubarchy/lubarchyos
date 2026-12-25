using Microsoft.Extensions.DependencyInjection;
using Microsoft.Extensions.DependencyInjection.Extensions;

namespace Lubarchy.Sdk;

/// <summary>
/// Dependency injection registration extensions for <see cref="LubarchyClient"/>.
/// </summary>
public static class ServiceCollectionExtensions
{
    /// <summary>
    /// Registers <see cref="LubarchyClientOptions"/> and a singleton <see cref="LubarchyClient"/>
    /// in the specified <see cref="IServiceCollection"/>.
    /// </summary>
    /// <param name="services">Target service collection.</param>
    /// <param name="configure">Optional callback to customize <see cref="LubarchyClientOptions"/>.</param>
    /// <returns>The same <see cref="IServiceCollection"/> instance for chaining.</returns>
    public static IServiceCollection AddLubarchyClient(
        this IServiceCollection services,
        Action<LubarchyClientOptions>? configure = null)
    {
        ArgumentNullException.ThrowIfNull(services);

        var options = new LubarchyClientOptions();
        configure?.Invoke(options);
        _ = options.GetBaseUri();

        services.AddSingleton(options);
        services.TryAddSingleton(sp => new LubarchyClient(sp.GetRequiredService<LubarchyClientOptions>()));
        return services;
    }
}
