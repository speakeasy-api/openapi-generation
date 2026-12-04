#nullable enable
using System;
using System.Collections.Generic;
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
        var sdk = new SDK(client: new StubClient(status, contentType));
        using var cts = new CancellationTokenSource(TimeSpan.FromMilliseconds(300));

        Task call = operation switch
        {
            "success-json" => sdk.ResponseBodies.ResponseBodies2xxJSONObjectAllOptionalPropertiesAsync(cts.Token),
            "success-bytes" => sdk.ResponseBodies.ResponseBodyBytesGetAsync(cancellationToken: cts.Token),
            _ => sdk.Errors.GetRequiredNullableErrorAsync(cts.Token),
        };

        await Assert.ThrowsAnyAsync<OperationCanceledException>(() => call.WaitAsync(TimeSpan.FromSeconds(10)));
    }

    private sealed class StubClient : IDefaultHttpClient
    {
        private readonly HttpStatusCode status;
        private readonly string contentType;

        public StubClient(HttpStatusCode status, string contentType)
        {
            this.status = status;
            this.contentType = contentType;
        }

        public Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken = default)
        {
            var response = new HttpResponseMessage(status) { Content = new StreamContent(new CancellableReadStream("{")) };
            response.Content.Headers.ContentType = new MediaTypeHeaderValue(contentType);
            return Task.FromResult(response);
        }

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request) => Task.FromResult(request);
    }
}
