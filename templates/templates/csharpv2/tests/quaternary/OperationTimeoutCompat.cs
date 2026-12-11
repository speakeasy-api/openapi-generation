#nullable enable
using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using Company.Product.Feature.Subnamespace;
using Company.Product.Feature.Subnamespace.Utils;
using Company.Product.Feature.Subnamespace.Utils.Retries;

public static partial class Compat
{
    public static SDK TimeoutSdk(ISDKHttpClient? client = null, TimeSpan? timeout = null) =>
        new SDK(apiKeyAuth: "token", serverUrl: Helpers.HttpBinUrl, client: client, timeout: timeout);

    public static async Task<long> CancelledRequestAsync(SDK sdk, long seconds, TimeSpan? timeout = null, CancellationToken cancellationToken = default) =>
        (await sdk.Cancellation.CancelledRequestAsync(seconds, new() { Timeout = timeout }, cancellationToken)).Object!.DelaySeconds;

    public static Task RetriesGetTimeoutAsync(SDK sdk, string requestId, RetryConfig retryConfig, TimeSpan? timeout) =>
        sdk.Retries.RetriesGetTimeoutAsync(requestId, new() { RequestId = requestId, RetryConfig = retryConfig, Timeout = timeout });

    public static async Task<long> RetriesConnectErrorGetAsync(SDK sdk, RetryConfig? retryConfig, TimeSpan? timeout = null, CancellationToken cancellationToken = default) =>
        (await sdk.Retries.RetriesConnectErrorGetAsync(new() { RetryConfig = retryConfig, Timeout = timeout }, cancellationToken)).Retries!.Retries;

    public static async Task<IAsyncEnumerable<object>> JsonEventsAsync(SDK sdk, TimeSpan? timeout = null, CancellationToken cancellationToken = default) =>
        (await sdk.Eventstreams.JsonAsync(new() { Timeout = timeout }, cancellationToken)).JsonEvent!;

    public static async Task<Func<Task<object?>>> PaginationCursorParamsAsync(SDK sdk, TimeSpan? timeout)
    {
        var next = (await sdk.Pagination.PaginationCursorParamsAsync(0, new() { Timeout = timeout })).Next!;
        return async () => await next();
    }
}
