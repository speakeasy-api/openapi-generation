using System.Net.Http;
using System.Threading.Tasks;
using Openapi;
using Openapi.Models.Errors;
using Openapi.Models.Operations;
using Openapi.Utils.Retries;
using Xunit;
using System.Net;
using System.Collections.Generic;
using System.Threading;
using Openapi.Hooks;
using Openapi.Utils;

public class RetriesShould
{
    public static string RequestID() => System.Guid.NewGuid().ToString();

    [Theory]
    [InlineData("reject")]
    [InlineData("reset")]
    public async Task RecoversAfterConnectionError(string fault)
    {
        var sdk = new SDK();
        var id = RequestID();
        var res = await sdk.Retries.RetriesGetRetryConnectionErrorsAsync(
            faultSettings: "{\"" + fault + "_count\":1}", numRetries: 2,
            requestId: id, requestIdQueryParameter: id);

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal(2, res.Retries.Retries);
        CommonHelpers.RecordTest("retries-retry-connection-errors-" + fault);
    }

    [Fact]
    public async Task RetriesSucceeds()
    {
        CommonHelpers.RecordTest("retries-succeeds");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Retries.RetriesGetAsync(requestId: RequestID());

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.NotNull(res);
        Assert.Equal(3, res.Retries.Retries);
    }

    [Fact]
    public async Task RetriesSucceedsWithBody()
    {
        CommonHelpers.RecordTest("retries-succeeds-with-body");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var req = new RetriesPostRequestBody { FieldOne = "one" };

        var res = await sdk.Retries.RetriesPostAsync(requestId: RequestID(), requestBody: req);

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.NotNull(res);
        Assert.Equal(3, res.Retries.Retries);
    }

    [Theory]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF)]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF)]
    public async Task RetriesPreserveUnvalidatedContentHeaders(RetryConfig.RetryStrategy strategy)
    {
        var client = new ContentHeaderRetryClient();
        var sdk = new SDK(serverUrl: "https://example.com", client: client);
        sdk.SDKConfiguration.Hooks.RegisterBeforeRequestHook(client);

        var res = await sdk.Retries.RetriesPostAsync(
            requestId: RequestID(),
            requestBody: new RetriesPostRequestBody { FieldOne = "one" },
            retryConfig: new RetryConfig(
                strategy: strategy,
                backoff: new BackoffStrategy(1, 1, 1000, 1, 0),
                retryConnectionErrors: false,
                maxRetries: 1
            )
        );

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal(2, client.Requests.Count);
        Assert.NotSame(client.Requests[0], client.Requests[1]);
        for (var i = 0; i < client.Requests.Count; i++)
        {
            var request = client.Requests[i];
            Assert.NotSame(client.OriginalRequest, request);
            Assert.NotNull(request.Content);
            Assert.Equal(new[] { "invalid media type" }, request.Content.Headers.GetValues("Content-Type"));
            Assert.Equal(new[] { "first", "second" }, request.Content.Headers.GetValues("X-Content-Values"));
            Assert.Equal(client.OriginalBody, client.Bodies[i]);
        }
    }

    private sealed class ContentHeaderRetryClient : DefaultHttpClient, IBeforeRequestHook
    {
        public HttpRequestMessage OriginalRequest { get; private set; } = null!;
        public byte[] OriginalBody { get; private set; } = System.Array.Empty<byte>();
        public List<HttpRequestMessage> Requests { get; } = new();
        public List<byte[]> Bodies { get; } = new();

        public async Task<HttpRequestMessage> BeforeRequestAsync(BeforeRequestContext hookCtx, HttpRequestMessage request)
        {
            OriginalRequest = request;
            Assert.NotNull(request.Content);
            OriginalBody = await request.Content.ReadAsByteArrayAsync();
            request.Content.Headers.Remove("Content-Type");
            Assert.True(request.Content.Headers.TryAddWithoutValidation("Content-Type", "invalid media type"));
            Assert.True(request.Content.Headers.TryAddWithoutValidation("X-Content-Values", new[] { "first", "second" }));
            return request;
        }

        public override async Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken? cancellationToken = null)
        {
            Requests.Add(request);
            Assert.NotNull(request.Content);
            Bodies.Add(await request.Content.ReadAsByteArrayAsync());
            return new HttpResponseMessage(Requests.Count == 1 ? HttpStatusCode.ServiceUnavailable : HttpStatusCode.OK)
            {
                RequestMessage = request,
                Content = new StringContent("{\"retries\":1}", System.Text.Encoding.UTF8, "application/json")
            };
        }
    }

    [Fact]
    public async Task RetriesTimeout()
    {
        CommonHelpers.RecordTest("retries-timeout");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var error = await Assert.ThrowsAsync<APIException>(
            async () =>
                await sdk.Retries.RetriesGetAsync(
                    requestId: RequestID(),
                    numRetries: 1000000000L,
                    retryConfig: new RetryConfig(
                        strategy: RetryConfig.RetryStrategy.BACKOFF,
                        backoff: new BackoffStrategy(
                            initialIntervalMs: 1L,
                            maxIntervalMs: 50L,
                            maxElapsedTimeMs: 100L,
                            exponent: 1.1,
                            jitterFactor: 0.5
                        ),
                        retryConnectionErrors: false
                    )
                )
        );

        Assert.Equal("API error occurred. Body: request failed please retry.", error.Message);
        Assert.Equal(HttpStatusCode.ServiceUnavailable, error.Response.StatusCode);
    }

    [Fact]
    public async Task RetriesConnectError()
    {
        CommonHelpers.RecordTest("retries-connect-error");

        var sdk = new SDK(
            serverUrl: Helpers.HttpBinUrl,
            retryConfig: new RetryConfig(
                strategy: RetryConfig.RetryStrategy.BACKOFF,
                backoff: new BackoffStrategy(
                    initialIntervalMs: 1L,
                    maxIntervalMs: 50L,
                    maxElapsedTimeMs: 1000L,
                    exponent: 1.1,
                    jitterFactor: 0.5
                ),
                retryConnectionErrors: false
            )
        );

        var error = await Assert.ThrowsAsync<HttpRequestException>(
            async () => await sdk.Retries.RetriesConnectErrorGetAsync()
        );

        Assert.True(error.Message.Contains("Connection refused") || error.Message.Contains("Cannot assign requested address"));
        Assert.False(error.StatusCode.HasValue);
    }

    [Fact]
    public async Task GlobalRetryConfigDisable()
    {
        CommonHelpers.RecordTest("retries-global-config-disable");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl, retryConfig: new RetryConfig(strategy: RetryConfig.RetryStrategy.NONE));

        var error = await Assert.ThrowsAsync<APIException>(
            async () => await sdk.Retries.RetriesGetAsync(requestId: RequestID(), numRetries: 2L)
        );

        Assert.Equal("API error occurred. Body: request failed please retry.", error.Message);
        Assert.Equal(HttpStatusCode.ServiceUnavailable, error.Response.StatusCode);
    }

    [Fact]
    public async Task GlobalRetryConfigSuccess()
    {
        CommonHelpers.RecordTest("retries-global-config-success");

        var sdk = new SDK(
            serverUrl: Helpers.HttpBinUrl,
            retryConfig: new RetryConfig(
                strategy: RetryConfig.RetryStrategy.BACKOFF,
                backoff: new BackoffStrategy(
                    initialIntervalMs: 1L,
                    maxIntervalMs: 50L,
                    maxElapsedTimeMs: 1000L,
                    exponent: 1.1,
                    jitterFactor: 0.5
                ),
                retryConnectionErrors: false
            )
        );

        var res = await sdk.Retries.RetriesGetAsync(requestId: RequestID(), numRetries: 20L);

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.NotNull(res);
        Assert.Equal(20, res.Retries.Retries);
    }

    [Fact]
    public async Task GlobalRetryConfigTimeout()
    {
        CommonHelpers.RecordTest("retries-global-config-timeout");

        var sdk = new SDK(
            serverUrl: Helpers.HttpBinUrl,
            retryConfig: new RetryConfig(
                strategy: RetryConfig.RetryStrategy.BACKOFF,
                backoff: new BackoffStrategy(
                    initialIntervalMs: 1L,
                    maxIntervalMs: 50L,
                    maxElapsedTimeMs: 100L,
                    exponent: 1.1,
                    jitterFactor: 0.5
                ),
                retryConnectionErrors: false
            )
        );

        var error = await Assert.ThrowsAsync<APIException>(
            async () => await sdk.Retries.RetriesGetAsync(requestId: RequestID(), numRetries: 30)
        );

        Assert.Equal("API error occurred. Body: request failed please retry.", error.Message);
        Assert.Equal(HttpStatusCode.ServiceUnavailable, error.Response.StatusCode);
    }

    [Fact]
    public async Task RespectRetryAfter()
    {
        CommonHelpers.RecordTest("retries-header");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Retries.RetriesAfterAsync(
            requestId: RequestID(),
            numRetries: 3L,
            retryAfterVal: 1L,
            retryConfig: new RetryConfig(
                strategy: RetryConfig.RetryStrategy.BACKOFF,
                backoff: new BackoffStrategy(
                    initialIntervalMs: 5000L,
                    maxIntervalMs: 10000L,
                    exponent: 1.1,
                    maxElapsedTimeMs: 10000L
                ),
                retryConnectionErrors: false
            )
        );

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.NotNull(res);
        Assert.Equal(3, res.Retries.Retries);
    }

    [Fact]
    public async Task AttemptCountBackoff()
    {
        CommonHelpers.RecordTest("retries-attempt-count-backoff");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Retries.RetriesAttemptCountAsync(
            requestId: RequestID(),
            numRetries: 3L,
            retryAfterMsVal: 1L
        );

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.NotNull(res);
        Assert.Equal(3, res.Retries.Retries);
    }

    [Fact]
    public async Task AttemptCountBackoffZero()
    {
        CommonHelpers.RecordTest("retries-attempt-count-zero");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var error = await Assert.ThrowsAsync<APIException>(
            async () =>
                await sdk.Retries.RetriesAttemptCountZeroAsync(
                    requestId: RequestID(),
                    numRetries: 2L,
                    retryAfterMsVal: 1L
                )
        );

        Assert.Equal("API error occurred. Body: request failed please retry.", error.Message);
        Assert.Equal(HttpStatusCode.ServiceUnavailable, error.Response.StatusCode);
    }
}
