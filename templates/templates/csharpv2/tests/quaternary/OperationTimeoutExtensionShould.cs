#nullable enable
using System;
using System.Diagnostics;
using System.Threading;
using System.Threading.Tasks;
using Xunit;

public class OperationTimeoutExtensionShould
{
    [Fact]
    public async Task BoundTheCallWithTheOperationTimeout()
    {
        var sdk = Compat.TimeoutSdk();
        var watch = Stopwatch.StartNew();

        var error = await Assert.ThrowsAsync<TaskCanceledException>(() => sdk.Cancellation.CancelledRequestWithOperationTimeoutAsync(3));

        Assert.IsType<TimeoutException>(error.InnerException);
        Assert.True(watch.Elapsed < TimeSpan.FromSeconds(3), $"The operation timeout must cut the request short, took {watch.Elapsed}");
    }

    [Fact]
    public async Task BoundTheCallWithTheOperationTimeoutWhenOptionsOmitTimeout()
    {
        var sdk = Compat.TimeoutSdk();
        var watch = Stopwatch.StartNew();

        var error = await Assert.ThrowsAsync<TaskCanceledException>(() => sdk.Cancellation.CancelledRequestWithOperationTimeoutAsync(3, new()));

        Assert.IsType<TimeoutException>(error.InnerException);
        Assert.True(watch.Elapsed < TimeSpan.FromSeconds(3), $"The operation timeout must cut the request short, took {watch.Elapsed}");
    }

    [Fact]
    public async Task PreferTheCallTimeout()
    {
        var sdk = Compat.TimeoutSdk();

        var res = await sdk.Cancellation.CancelledRequestWithOperationTimeoutAsync(2, new() { Timeout = TimeSpan.FromSeconds(5) });

        Assert.Equal(2, res.Object!.DelaySeconds);
    }

    [Fact]
    public async Task PreferTheSdkTimeout()
    {
        var sdk = Compat.TimeoutSdk(timeout: TimeSpan.FromSeconds(5));

        var res = await sdk.Cancellation.CancelledRequestWithOperationTimeoutAsync(2);

        Assert.Equal(2, res.Object!.DelaySeconds);
    }

    [Fact]
    public async Task DisableTheOperationTimeoutWithAnInfiniteCallTimeout()
    {
        var sdk = Compat.TimeoutSdk();

        var res = await sdk.Cancellation.CancelledRequestWithOperationTimeoutAsync(2, new() { Timeout = Timeout.InfiniteTimeSpan });

        Assert.Equal(2, res.Object!.DelaySeconds);
    }
}
