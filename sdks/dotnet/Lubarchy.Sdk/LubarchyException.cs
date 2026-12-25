using System.Net;

namespace Lubarchy.Sdk;

/// <summary>
/// Exception thrown when a request to the <c>lubarchy-core</c> HTTP IPC daemon fails
/// or returns an invalid response payload.
/// </summary>
public sealed class LubarchyException : Exception
{
    /// <summary>
    /// Initializes a new instance of the <see cref="LubarchyException"/> class.
    /// </summary>
    /// <param name="message">Human-readable error description.</param>
    /// <param name="statusCode">HTTP status code returned by the daemon, if available.</param>
    /// <param name="responseBody">Raw response body returned by the daemon, if available.</param>
    /// <param name="innerException">Underlying exception that caused the failure, if any.</param>
    public LubarchyException(
        string message,
        HttpStatusCode? statusCode = null,
        string? responseBody = null,
        Exception? innerException = null)
        : base(message, innerException)
    {
        StatusCode = statusCode;
        ResponseBody = responseBody;
    }

    /// <summary>
    /// Gets the HTTP status code returned by the daemon, if the server responded.
    /// </summary>
    public HttpStatusCode? StatusCode { get; }

    /// <summary>
    /// Gets the raw response body returned by the daemon, if available.
    /// </summary>
    public string? ResponseBody { get; }
}
