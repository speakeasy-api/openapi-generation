#nullable enable
using System;
using System.Collections.Generic;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Threading.Tasks;
using Company.Product.Feature.Subnamespace;
using Company.Product.Feature.Subnamespace.Utils;
using Xunit;

public class BodyReadCancellationShould
{
    private static readonly TimeSpan Deadline = TimeSpan.FromSeconds(10);
    private const string AbandonedReadFault = StallingStream.AbandonedReadFault;

    public static IEnumerable<object[]> StalledBodies()
    {
        foreach (var throwOnDispose in new[] { false, true })
        {
            yield return new object[] { "success-json", HttpStatusCode.OK, "application/json", throwOnDispose };
            yield return new object[] { "success-bytes", HttpStatusCode.OK, "application/octet-stream", throwOnDispose };
            yield return new object[] { "declared-error", HttpStatusCode.BadRequest, "application/json", throwOnDispose };
            yield return new object[] { "undeclared-error", HttpStatusCode.InternalServerError, "application/json", throwOnDispose };
        }
    }

    [Theory]
    [MemberData(nameof(StalledBodies))]
    public async Task CancelDuringStalledBodyReadThrowsOperationCanceled(string operation, HttpStatusCode status, string contentType, bool throwOnDispose)
    {
        var body = new StallingStream("{", throwOnDispose, faultAbandonedRead: true);
        var sdk = new SDK(apiKeyAuth: "token", client: new StubClient(status, contentType, body));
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
        Assert.True(body.Disposed, "The stalled response body should be disposed on cancellation");
        if (throwOnDispose)
        {
            Assert.IsType<IOException>(error.InnerException);
        }
    }

    [Theory]
    [InlineData(false, false)]
    [InlineData(true, false)]
    [InlineData(false, true)]
    [InlineData(true, true)]
    public async Task CancelDuringPendingEventStreamReadStopsEnumeration(bool enumeratorTokenOnly, bool throwOnDispose)
    {
        var body = new StallingStream("data: first\n\n", throwOnDispose, faultAbandonedRead: true);
        var sdk = new SDK(apiKeyAuth: "token", client: new StubClient(HttpStatusCode.OK, "text/event-stream", body));
        using var cts = new CancellationTokenSource();

        var res = await sdk.Eventstreams.TextAsync(cancellationToken: enumeratorTokenOnly ? CancellationToken.None : cts.Token);
        await using var enumerator = res.TextEvent!.GetAsyncEnumerator(enumeratorTokenOnly ? cts.Token : CancellationToken.None);

        Assert.True(await enumerator.MoveNextAsync());
        Assert.Equal("first", enumerator.Current.Data);

        var pendingRead = enumerator.MoveNextAsync().AsTask();
        await body.Stalled.WaitAsync(Deadline);
        cts.Cancel();

        var error = await Assert.ThrowsAnyAsync<OperationCanceledException>(() => pendingRead.WaitAsync(Deadline));
        Assert.Equal(cts.Token, error.CancellationToken);
        Assert.True(body.Disposed, "The event stream should be disposed on cancellation");
        if (throwOnDispose)
        {
            Assert.IsType<IOException>(error.InnerException);
        }
    }

    [Fact]
    public async Task CancelWithThrowingDisposalStillObservesTheAbandonedRead()
    {
        var unobserved = 0;
        EventHandler<UnobservedTaskExceptionEventArgs> handler = (_, e) =>
        {
            if (e.Exception.ToString().Contains(AbandonedReadFault))
            {
                Interlocked.Increment(ref unobserved);
                e.SetObserved();
            }
        };
        TaskScheduler.UnobservedTaskException += handler;
        try
        {
            using var cts = new CancellationTokenSource();
            var error = await AbandonReadWithThrowingDisposal(cts);

            Assert.Equal(cts.Token, error.CancellationToken);
            Assert.IsType<IOException>(error.InnerException);

            GC.Collect();
            GC.WaitForPendingFinalizers();
            GC.Collect();
            Assert.Equal(0, Volatile.Read(ref unobserved));
        }
        finally
        {
            TaskScheduler.UnobservedTaskException -= handler;
        }
    }

    [MethodImpl(MethodImplOptions.NoInlining)]
    private static async Task<OperationCanceledException> AbandonReadWithThrowingDisposal(CancellationTokenSource cts)
    {
        var read = new TaskCompletionSource<string>(TaskCreationOptions.RunContinuationsAsynchronously);
        var pending = Utilities.WhenCompletedOrCancelledAsync(read.Task, new FaultingOwner(read), cts.Token);
        cts.Cancel();
        return await Assert.ThrowsAnyAsync<OperationCanceledException>(() => pending.WaitAsync(Deadline));
    }

    private sealed class FaultingOwner : IDisposable
    {
        private readonly TaskCompletionSource<string> read;

        public FaultingOwner(TaskCompletionSource<string> read)
        {
            this.read = read;
        }

        public void Dispose()
        {
            read.TrySetException(new IOException(AbandonedReadFault));
            throw new IOException("dispose failed");
        }
    }

    private sealed class StubClient : ISDKHttpClient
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
