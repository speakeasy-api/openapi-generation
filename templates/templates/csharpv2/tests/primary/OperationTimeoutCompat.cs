#nullable enable
using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using Openapi;
using Openapi.Utils;
using Openapi.Utils.Retries;

public static partial class Compat
{
    public static SDK TimeoutSdk(IDefaultHttpClient? client = null, TimeSpan? timeout = null) =>
        new SDK(serverUrl: Helpers.HttpBinUrl, client: client, timeout: timeout);

    public static async Task<long> CancelledRequestAsync(SDK sdk, long seconds, TimeSpan? timeout = null, CancellationToken cancellationToken = default) =>
        (await sdk.Cancellation.CancelledRequestAsync(seconds, timeout: timeout, cancellationToken: cancellationToken)).Object!.DelaySeconds;

    public static Task RetriesGetTimeoutAsync(SDK sdk, string requestId, RetryConfig retryConfig, TimeSpan? timeout) =>
        sdk.Retries.RetriesGetTimeoutAsync(requestId, requestId: requestId, retryConfig: retryConfig, timeout: timeout);

    public static async Task<long> RetriesConnectErrorGetAsync(SDK sdk, RetryConfig? retryConfig, TimeSpan? timeout = null, CancellationToken cancellationToken = default) =>
        (await sdk.Retries.RetriesConnectErrorGetAsync(retryConfig: retryConfig, timeout: timeout, cancellationToken: cancellationToken)).Retries!.Retries;

    public static async Task<IAsyncEnumerable<object>> JsonEventsAsync(SDK sdk, TimeSpan? timeout = null, CancellationToken cancellationToken = default) =>
        (await sdk.Eventstreams.JsonAsync(timeout: timeout, cancellationToken: cancellationToken)).JsonEvent!;

    public static async Task<Func<Task<object?>>> PaginationCursorParamsAsync(SDK sdk, TimeSpan? timeout)
    {
        var next = (await sdk.Pagination.PaginationCursorParamsAsync(0, timeout: timeout)).Next!;
        return async () => await next();
    }
}
