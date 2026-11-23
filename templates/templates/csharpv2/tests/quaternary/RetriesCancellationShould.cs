#nullable enable
using System;
using System.Diagnostics;
using System.Net;
using System.Net.Http;
using System.Runtime.CompilerServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using Company.Product.Feature.Subnamespace;
using Company.Product.Feature.Subnamespace.Hooks;
using Company.Product.Feature.Subnamespace.Utils;
using Company.Product.Feature.Subnamespace.Utils.Retries;
using Xunit;

public class RetriesCancellationShould
{
    private static readonly TimeSpan Deadline = TimeSpan.FromSeconds(10);
    private const int TimerToleranceMs = 20;

    [Theory]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF)]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF)]
    public async Task CancelDuringBackoffThrowsOperationCanceled(RetryConfig.RetryStrategy strategy)
    {
        var testThread = Environment.CurrentManagedThreadId;
        var sendThread = 0;
        var client = new StubClient((_, _) =>
        {
            sendThread = Environment.CurrentManagedThreadId;
            return Task.FromException<HttpResponseMessage>(new HttpRequestException("connection failed"));
        });
        var sdk = new SDK(apiKeyAuth: "token", client: client);
        using var cts = new CancellationTokenSource();

        var call = sdk.Retries.RetriesConnectErrorGetAsync(
            options: new() { RetryConfig = Config(strategy, intervalMs: 60_000, maxElapsedTimeMs: 600_000, retryConnectionErrors: true, maxRetries: 100) },
            cancellationToken: cts.Token
        );

        // The first send fails synchronously on this thread, so the call has reached the backoff delay when it returns.
        Assert.Equal(1, client.Attempts);
        Assert.Equal(testThread, sendThread);
        Assert.False(call.IsCompleted);
        cts.Cancel();

        var error = await Assert.ThrowsAnyAsync<OperationCanceledException>(() => call.WaitAsync(Deadline));
        Assert.Equal(cts.Token, error.CancellationToken);
        Assert.Equal(1, client.Attempts);
    }

    [Theory]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF)]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF)]
    public async Task CancelDuringSendIsNotRetried(RetryConfig.RetryStrategy strategy)
    {
        var sending = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        var client = new StubClient(async (_, token) =>
        {
            sending.TrySetResult();
            await Task.Delay(Timeout.Infinite, token);
            throw new InvalidOperationException("unreachable");
        });
        var sdk = new SDK(apiKeyAuth: "token", client: client);
        using var cts = new CancellationTokenSource();

        var call = sdk.Retries.RetriesConnectErrorGetAsync(
            options: new() { RetryConfig = Config(strategy, intervalMs: 1, maxElapsedTimeMs: 2_000, retryConnectionErrors: true, maxRetries: 100) },
            cancellationToken: cts.Token
        );
        await sending.Task.WaitAsync(Deadline);
        cts.Cancel();

        var error = await Assert.ThrowsAnyAsync<OperationCanceledException>(() => call.WaitAsync(Deadline));
        Assert.Equal(cts.Token, error.CancellationToken);
        Assert.Equal(1, client.Attempts);
    }

    [Theory]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF, true)]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF, false)]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, true)]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, false)]
    public async Task ConnectionErrorWithoutCallerCancellationIsRetried(RetryConfig.RetryStrategy strategy, bool timeout)
    {
        using var cts = new CancellationTokenSource();
        var client = new StubClient(
            (_, _) => Task.FromException<HttpResponseMessage>(timeout
                ? new TaskCanceledException("timeout", new TimeoutException())
                : new HttpRequestException("connection failed")),
            then: (_, _) => Task.FromResult(RetriesBody()));
        var sdk = new SDK(apiKeyAuth: "token", client: client);

        var res = await sdk.Retries.RetriesConnectErrorGetAsync(
            options: new() { RetryConfig = Config(strategy, intervalMs: 1, maxElapsedTimeMs: 5_000, retryConnectionErrors: true, maxRetries: 1) },
            cancellationToken: cts.Token
        ).WaitAsync(Deadline);

        Assert.Equal(1, res.Retries!.Retries);
        Assert.Equal(2, client.Attempts);
    }

    [Theory]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF)]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF)]
    public async Task ExhaustedConnectionErrorsThrowTheConnectionError(RetryConfig.RetryStrategy strategy)
    {
        HttpRequestException? last = null;
        var client = new StubClient((_, _) =>
        {
            last = new HttpRequestException("connection failed");
            return Task.FromException<HttpResponseMessage>(last);
        });
        var hook = new CapturingAfterErrorHook();
        var sdk = new SDK(apiKeyAuth: "token", client: client);
        sdk.SDKConfiguration.Hooks.RegisterAfterErrorHook(hook);

        var call = sdk.Retries.RetriesConnectErrorGetAsync(
            options: new() { RetryConfig = Config(strategy, intervalMs: 1, maxElapsedTimeMs: 100, retryConnectionErrors: true, maxRetries: 1) }
        );

        var error = await Assert.ThrowsAsync<HttpRequestException>(() => call.WaitAsync(Deadline));
        Assert.Same(last, error);
        Assert.Same(last, hook.Error);
    }

    [Theory]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF, false)]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF, true)]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, false)]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, true)]
    public async Task RethrownErrorsKeepTheirStackTrace(RetryConfig.RetryStrategy strategy, bool retryable)
    {
        var client = new StubClient((_, _) => FailingSend(retryable));
        var sdk = new SDK(apiKeyAuth: "token", client: client);

        var call = sdk.Retries.RetriesConnectErrorGetAsync(
            options: new() { RetryConfig = Config(strategy, intervalMs: 1, maxElapsedTimeMs: 50, retryConnectionErrors: true, maxRetries: 1) }
        );

        var error = await Assert.ThrowsAnyAsync<Exception>(() => call.WaitAsync(Deadline));
        Assert.IsType(retryable ? typeof(HttpRequestException) : typeof(InvalidOperationException), error);
        Assert.Contains(nameof(FailingSend), error.StackTrace);
    }

    [Theory]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF, "Retry-After", "30")]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF, "Retry-After", "2147484")]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF, "Retry-After", "9223372036854775807")]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF, "Retry-After", HttpDateInThirtyDays)]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF, "retry-after-ms", "60000")]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, "Retry-After", "30")]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, "Retry-After", "2147484")]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, "Retry-After", "9223372036854775807")]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, "Retry-After", HttpDateInThirtyDays)]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, "retry-after-ms", "60000")]
    public async Task RetryAfterDelayIsCappedAtMaxInterval(RetryConfig.RetryStrategy strategy, string header, string value)
    {
        if (value == HttpDateInThirtyDays)
        {
            value = DateTimeOffset.UtcNow.AddDays(30).ToString("R");
        }
        var client = new StubClient((_, _) =>
        {
            var response = new HttpResponseMessage(HttpStatusCode.ServiceUnavailable) { Content = new StringContent("") };
            response.Headers.TryAddWithoutValidation(header, value);
            return Task.FromResult(response);
        }, then: (_, _) => Task.FromResult(RetriesBody()));
        var sdk = new SDK(apiKeyAuth: "token", client: client);

        var res = await sdk.Retries.RetriesConnectErrorGetAsync(
            options: new() { RetryConfig = Config(strategy, intervalMs: 50, maxElapsedTimeMs: 60_000, retryConnectionErrors: false, maxRetries: 1) }
        ).WaitAsync(Deadline);

        Assert.Equal(1, res.Retries!.Retries);
        Assert.Equal(2, client.Attempts);
    }

    [Fact]
    public async Task CancelDuringSendIsNotRetriedWhenNoRetriesRemain()
    {
        var sending = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        var client = new StubClient(async (_, token) =>
        {
            sending.TrySetResult();
            await Task.Delay(Timeout.Infinite, token);
            throw new InvalidOperationException("unreachable");
        });
        var sdk = new SDK(apiKeyAuth: "token", client: client);
        using var cts = new CancellationTokenSource();

        var call = sdk.Retries.RetriesConnectErrorGetAsync(
            options: new() { RetryConfig = Config(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, intervalMs: 1, maxElapsedTimeMs: 2_000, retryConnectionErrors: true, maxRetries: 0) },
            cancellationToken: cts.Token
        );
        await sending.Task.WaitAsync(Deadline);
        cts.Cancel();

        var error = await Assert.ThrowsAnyAsync<OperationCanceledException>(() => call.WaitAsync(Deadline));
        Assert.Equal(cts.Token, error.CancellationToken);
        Assert.Equal(1, client.Attempts);
    }

    [Theory]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF, "Retry-After", "1", 1_000)]
    [InlineData(RetryConfig.RetryStrategy.BACKOFF, "retry-after-ms", "50", 50)]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, "Retry-After", "1", 1_000)]
    [InlineData(RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF, "retry-after-ms", "50", 50)]
    public async Task RetryAfterBelowMaxIntervalIsHonoured(RetryConfig.RetryStrategy strategy, string header, string value, int requestedWaitMs)
    {
        var sinceFirstSend = new Stopwatch();
        var waited = TimeSpan.Zero;
        var client = new StubClient((_, _) =>
        {
            var response = new HttpResponseMessage(HttpStatusCode.ServiceUnavailable) { Content = new StringContent("") };
            response.Headers.TryAddWithoutValidation(header, value);
            sinceFirstSend.Start();
            return Task.FromResult(response);
        }, then: (_, _) =>
        {
            waited = sinceFirstSend.Elapsed;
            return Task.FromResult(RetriesBody());
        });
        var sdk = new SDK(apiKeyAuth: "token", client: client);

        var res = await sdk.Retries.RetriesConnectErrorGetAsync(
            options: new() { RetryConfig = Config(strategy, intervalMs: 60_000, maxElapsedTimeMs: 600_000, retryConnectionErrors: false, maxRetries: 1) }
        ).WaitAsync(Deadline);

        Assert.Equal(1, res.Retries!.Retries);
        Assert.Equal(2, client.Attempts);
        Assert.InRange(waited, TimeSpan.FromMilliseconds(requestedWaitMs - TimerToleranceMs), Deadline);
    }

    private const string HttpDateInThirtyDays = "http-date-in-thirty-days";

    private static HttpResponseMessage RetriesBody() => new HttpResponseMessage(HttpStatusCode.OK)
    {
        Content = new StringContent("{\"retries\":1}", Encoding.UTF8, "application/json"),
    };

    private static RetryConfig Config(RetryConfig.RetryStrategy strategy, long intervalMs, long maxElapsedTimeMs, bool retryConnectionErrors, int maxRetries = 4) =>
        new RetryConfig(
            strategy: strategy,
            backoff: new BackoffStrategy(
                initialIntervalMs: intervalMs,
                maxIntervalMs: intervalMs,
                maxElapsedTimeMs: maxElapsedTimeMs,
                exponent: 1.1,
                jitterFactor: 0
            ),
            retryConnectionErrors: retryConnectionErrors,
            maxRetries: strategy == RetryConfig.RetryStrategy.ATTEMPT_COUNT_BACKOFF ? maxRetries : null
        );

    [MethodImpl(MethodImplOptions.NoInlining)]
    private static Task<HttpResponseMessage> FailingSend(bool retryable) =>
        throw (retryable ? new HttpRequestException("connection failed") : new InvalidOperationException("send failed"));

    private sealed class CapturingAfterErrorHook : IAfterErrorHook
    {
        public Exception? Error { get; private set; }

        public Task<(HttpResponseMessage?, Exception?)> AfterErrorAsync(AfterErrorContext hookCtx, HttpResponseMessage? response, Exception? error)
        {
            Error = error;
            return Task.FromResult((response, error));
        }
    }

    private sealed class StubClient : ISDKHttpClient
    {
        private readonly Func<HttpRequestMessage, CancellationToken, Task<HttpResponseMessage>> first;
        private readonly Func<HttpRequestMessage, CancellationToken, Task<HttpResponseMessage>> then;
        private int attempts;

        public StubClient(
            Func<HttpRequestMessage, CancellationToken, Task<HttpResponseMessage>> first,
            Func<HttpRequestMessage, CancellationToken, Task<HttpResponseMessage>>? then = null)
        {
            this.first = first;
            this.then = then ?? first;
        }

        public int Attempts => Volatile.Read(ref attempts);

        public Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken = default) =>
            Interlocked.Increment(ref attempts) == 1 ? first(request, cancellationToken) : then(request, cancellationToken);

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request) => Task.FromResult(request);
    }
}
