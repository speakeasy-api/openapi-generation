#nullable enable
using System.Collections.Generic;
using System.Net;
using System.Threading.Tasks;
using Company.Product.Feature.Subnamespace;
using Company.Product.Feature.Subnamespace.Models.Errors;
using Company.Product.Feature.Subnamespace.Utils.Retries;
using Xunit;
using static SyncOverAsync;

public class SyncOverAsyncShould
{
    [Fact]
    public async Task BlockingCallWithAsyncHooksCompletes()
    {
        var client = new StubClient(_ => Json(HttpStatusCode.OK, "{}"));
        var sdk = new SDK(apiKeyAuth: "token", client: client);
        RegisterAsyncHooks(sdk.SDKConfiguration.Hooks);

        var res = await CallBlocking(() => sdk.ResponseBodies.ResponseBodies2xxJSONObjectAllOptionalPropertiesAsync());

        Assert.Equal(200, res.StatusCode);
        Assert.Equal(1, client.Attempts);
    }

    [Fact]
    public async Task BlockingCallWithAsyncAfterErrorHookThrowsTheApiError()
    {
        var sdk = new SDK(apiKeyAuth: "token", client: new StubClient(_ => Json(HttpStatusCode.InternalServerError, "{}")));
        RegisterAsyncHooks(sdk.SDKConfiguration.Hooks);

        var error = await Assert.ThrowsAsync<APIException>(() => CallBlocking(() => sdk.Errors.GetRequiredNullableErrorAsync()));

        Assert.Equal(500, error.StatusCode);
    }

    [Fact]
    public async Task BlockingRetriedCallCompletes()
    {
        var client = new StubClient(attempt => attempt == 1
            ? Json(HttpStatusCode.ServiceUnavailable, "{}")
            : Json(HttpStatusCode.OK, "{\"retries\":1}"));
        var sdk = new SDK(apiKeyAuth: "token", client: client);
        var retryConfig = new RetryConfig(
            strategy: RetryConfig.RetryStrategy.BACKOFF,
            backoff: new BackoffStrategy(initialIntervalMs: 1, maxIntervalMs: 1, maxElapsedTimeMs: 5_000, exponent: 1.1, jitterFactor: 0),
            retryConnectionErrors: false
        );

        var res = await CallBlocking(() => sdk.Retries.RetriesGetAsync(requestId: "request", options: new() { RetryConfig = retryConfig }));

        Assert.Equal(1, res.Retries!.Retries);
        Assert.Equal(2, client.Attempts);
    }

    [Fact]
    public async Task BlockingNextPageCompletes()
    {
        var client = new StubClient(_ => Json(HttpStatusCode.OK, "{\"numPages\":1,\"resultArray\":[1]}"));
        var sdk = new SDK(apiKeyAuth: "token", client: client);
        var first = await CallBlocking(() => sdk.Pagination.PaginationLimitOffsetPageParamsAsync(page: 1));

        var next = await CallBlocking(() => first.Next!());

        Assert.Equal(new List<long> { 1 }, next!.Res!.ResultArray);
        Assert.Equal(2, client.Attempts);
    }

    [Fact]
    public async Task BlockingEventStreamReadCompletes()
    {
        var sdk = new SDK(apiKeyAuth: "token", client: new StubClient(_ => Content(HttpStatusCode.OK, "data: first\n\n", "text/event-stream")));
        var res = await CallBlocking(() => sdk.Eventstreams.TextAsync());
        var events = res.TextEvent!.GetAsyncEnumerator();

        Assert.True(await CallBlocking(() => events.MoveNextAsync().AsTask()));
        Assert.Equal("first", events.Current.Data);
        Assert.False(await CallBlocking(() => events.MoveNextAsync().AsTask()));
        await events.DisposeAsync();
    }

    [Fact]
    public async Task BlockingCallThroughTheDefaultHttpClientCompletes()
    {
        var res = await WithLoopbackServer("{}", serverUrl =>
            CallBlocking(() => new SDK(apiKeyAuth: "token", serverUrl: serverUrl).ResponseBodies.ResponseBodies2xxJSONObjectAllOptionalPropertiesAsync()));

        Assert.Equal(200, res.StatusCode);
    }
}
