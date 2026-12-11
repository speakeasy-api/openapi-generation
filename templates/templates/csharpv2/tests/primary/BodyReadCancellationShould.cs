#nullable enable
using System;
using System.Collections.Generic;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Threading;
using System.Threading.Tasks;
using Openapi;
using Openapi.Utils;
using Xunit;

public class BodyReadCancellationShould
{
    private static readonly TimeSpan Deadline = TimeSpan.FromSeconds(10);

    public static IEnumerable<object[]> StalledBodies() => new[]
    {
        new object[] { "success-json", HttpStatusCode.OK, "application/json" },
        new object[] { "success-bytes", HttpStatusCode.OK, "application/octet-stream" },
        new object[] { "declared-error", HttpStatusCode.BadRequest, "application/json" },
        new object[] { "undeclared-error", HttpStatusCode.InternalServerError, "application/json" },
    };

    [Theory]
    [MemberData(nameof(StalledBodies))]
    public async Task CancelDuringStalledBodyReadThrowsOperationCanceled(string operation, HttpStatusCode status, string contentType)
    {
        var body = new StallingStream("{", throwOnDispose: false, faultAbandonedRead: true);
        var sdk = new SDK(client: new StubClient(status, contentType, body));
        using var cts = new CancellationTokenSource();

        Task call = operation switch
        {
            "success-json" => sdk.ResponseBodies.ResponseBodies2xxJSONObjectAllOptionalPropertiesAsync(cancellationToken: cts.Token),
            "success-bytes" => sdk.ResponseBodies.ResponseBodyBytesGetAsync(cancellationToken: cts.Token),
            _ => sdk.Errors.GetRequiredNullableErrorAsync(cancellationToken: cts.Token),
        };
        await body.Stalled.WaitAsync(Deadline);
        cts.Cancel();

        var error = await Assert.ThrowsAnyAsync<OperationCanceledException>(() => call.WaitAsync(Deadline));
        Assert.Equal(cts.Token, error.CancellationToken);
    }

    private sealed class StubClient : IDefaultHttpClient
    {
        private readonly HttpStatusCode status;
        private readonly string contentType;
        private readonly Stream body;

        public StubClient(HttpStatusCode status, string contentType, Stream body)
        {
            this.status = status;
            this.contentType = contentType;
            this.body = body;
        }

        public Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken = default)
        {
            var response = new HttpResponseMessage(status) { Content = new StreamContent(body) };
            response.Content.Headers.ContentType = new MediaTypeHeaderValue(contentType);
            return Task.FromResult(response);
        }

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request) => Task.FromResult(request);
    }
}
