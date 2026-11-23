#nullable enable
using Openapi.Utils;
using System.Collections.Generic;
using System.Net;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;

internal sealed record SentPart(string? Name, string? FileName, string? ContentType, byte[] Bytes);

internal sealed record SentRequest(
    HttpMethod Method,
    string Path,
    string? ContentType,
    string? Body,
    IReadOnlyList<SentPart> Parts
);

internal sealed class CapturingHttpClient : IDefaultHttpClient
{
    public List<SentRequest> Requests { get; } = new();

    public async Task<HttpResponseMessage> SendAsync(
        HttpRequestMessage request,
        CancellationToken cancellationToken = default
    )
    {
        var parts = new List<SentPart>();
        string? body = null;
        if (request.Content is MultipartFormDataContent multipart)
        {
            foreach (var part in multipart)
            {
                parts.Add(
                    new SentPart(
                        part.Headers.ContentDisposition?.Name?.Trim('"'),
                        part.Headers.ContentDisposition?.FileName?.Trim('"'),
                        part.Headers.ContentType?.MediaType,
                        await part.ReadAsByteArrayAsync()
                    )
                );
            }
        }
        else if (request.Content != null)
        {
            body = await request.Content.ReadAsStringAsync();
        }

        Requests.Add(
            new SentRequest(
                request.Method,
                request.RequestUri!.AbsolutePath,
                request.Content?.Headers.ContentType?.MediaType,
                body,
                parts
            )
        );
        return new HttpResponseMessage(HttpStatusCode.OK) { RequestMessage = request };
    }

    public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request) =>
        Task.FromResult(request);
}
