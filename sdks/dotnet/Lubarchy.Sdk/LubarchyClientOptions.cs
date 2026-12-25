namespace Lubarchy.Sdk;

/// <summary>
/// Configuration options for <see cref="LubarchyClient"/>.
/// </summary>
public sealed class LubarchyClientOptions
{
    /// <summary>
    /// Default base URL of the local <c>lubarchy-core</c> HTTP IPC daemon.
    /// </summary>
    public const string DefaultBaseUrl = "http://127.0.0.1:7777";

    /// <summary>
    /// Gets or sets the base URL of the <c>lubarchy-core</c> HTTP IPC daemon.
    /// </summary>
    public string BaseUrl { get; set; } = DefaultBaseUrl;

    /// <summary>
    /// Gets or sets the per-request timeout applied when <see cref="LubarchyClient"/>
    /// creates its own <see cref="HttpClient"/> instance.
    /// </summary>
    public TimeSpan Timeout { get; set; } = TimeSpan.FromSeconds(30);

    /// <summary>
    /// Validates the configured options and returns the normalized base URI ending with <c>/</c>.
    /// </summary>
    /// <returns>Normalized absolute HTTP or HTTPS <see cref="Uri"/>.</returns>
    /// <exception cref="ArgumentException">Thrown when <see cref="BaseUrl"/> is empty or not an absolute HTTP/HTTPS URI.</exception>
    /// <exception cref="ArgumentOutOfRangeException">Thrown when <see cref="Timeout"/> is not positive or infinite.</exception>
    public Uri GetBaseUri()
    {
        if (string.IsNullOrWhiteSpace(BaseUrl))
        {
            throw new ArgumentException("BaseUrl cannot be null or whitespace.", nameof(BaseUrl));
        }

        if (!Uri.TryCreate(BaseUrl.Trim(), UriKind.Absolute, out var uri) ||
            (uri.Scheme != Uri.UriSchemeHttp && uri.Scheme != Uri.UriSchemeHttps))
        {
            throw new ArgumentException(
                $"BaseUrl '{BaseUrl}' must be an absolute http:// or https:// URI.",
                nameof(BaseUrl));
        }

        if (Timeout <= TimeSpan.Zero && Timeout != System.Threading.Timeout.InfiniteTimeSpan)
        {
            throw new ArgumentOutOfRangeException(
                nameof(Timeout),
                Timeout,
                "Timeout must be greater than zero or InfiniteTimeSpan.");
        }

        return NormalizeTrailingSlash(uri);
    }

    internal static Uri NormalizeTrailingSlash(Uri uri)
    {
        var text = uri.AbsoluteUri;
        return text.EndsWith('/') ? uri : new Uri(text + "/", UriKind.Absolute);
    }
}
