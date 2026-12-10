#nullable enable
using System;
using System.Collections.Generic;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Runtime.CompilerServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using Company.Product.Feature.Subnamespace;
using Company.Product.Feature.Subnamespace.Utils;
using Xunit;

public class BodyReadCancellationShould
{
    private static readonly TimeSpan Deadline = TimeSpan.FromSeconds(10);
    private const string AbandonedReadFault = "abandoned read fault";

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
        var body = new StallingStream("{", throwOnDispose);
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
    public async Task CancelDuringPendingEventStreamReadStopsTheStream(bool viaEnumerator, bool throwOnDispose)
    {
        var body = new StallingStream("data: first\n\n", throwOnDispose);
        var sdk = new SDK(apiKeyAuth: "token", client: new StubClient(HttpStatusCode.OK, "text/event-stream", body));
        using var cts = new CancellationTokenSource();

        var res = await sdk.Eventstreams.TextAsync(cancellationToken: cts.Token);
        var stream = res.TextEvent!;
        Task pendingRead;
        if (viaEnumerator)
        {
            var enumerator = stream.GetAsyncEnumerator(cts.Token);
            Assert.True(await enumerator.MoveNextAsync());
            Assert.Equal("first", enumerator.Current.Data);
            pendingRead = enumerator.MoveNextAsync().AsTask();
        }
        else
        {
            Assert.Equal("first", (await stream.Next(cts.Token))!.Data);
            pendingRead = stream.Next(cts.Token);
        }
        await body.Stalled.WaitAsync(Deadline);
        cts.Cancel();

        var error = await Assert.ThrowsAnyAsync<OperationCanceledException>(() => pendingRead.WaitAsync(Deadline));
        Assert.Equal(cts.Token, error.CancellationToken);
        Assert.True(body.Disposed, "The event stream body should be disposed on cancellation");
        Assert.True(stream.IsClosed);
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

        public Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken? cancellationToken = null)
        {
            var response = new HttpResponseMessage(status) { Content = new StreamContent(body) };
            response.Content.Headers.ContentType = new MediaTypeHeaderValue(contentType);
            return Task.FromResult(response);
        }

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request) => Task.FromResult(request);
    }

    // Serves its prefix, then blocks every read until the read's token is cancelled or the stream is disposed,
    // as a network response stream does when the server stalls. With throwOnDispose, the first disposal faults the
    // pending read and then throws, as a failing transport close does.
    private sealed class StallingStream : MemoryStream
    {
        private readonly TaskCompletionSource<int> released = new(TaskCreationOptions.RunContinuationsAsynchronously);
        private readonly TaskCompletionSource stalled = new(TaskCreationOptions.RunContinuationsAsynchronously);
        private readonly bool throwOnDispose;
        private int disposed;

        public StallingStream(string prefix, bool throwOnDispose) : base(Encoding.UTF8.GetBytes(prefix))
        {
            this.throwOnDispose = throwOnDispose;
        }

        public bool Disposed => Volatile.Read(ref disposed) != 0;

        public Task Stalled => stalled.Task;

        public override Task<int> ReadAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken) =>
            Position < Length ? base.ReadAsync(buffer, offset, count, cancellationToken) : Stall(cancellationToken);

        public override ValueTask<int> ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default) =>
            Position < Length ? base.ReadAsync(buffer, cancellationToken) : new ValueTask<int>(Stall(cancellationToken));

        protected override void Dispose(bool disposing)
        {
            var first = Interlocked.Exchange(ref disposed, 1) == 0;
            released.TrySetException(throwOnDispose ? new IOException(AbandonedReadFault) : new ObjectDisposedException(nameof(StallingStream)));
            base.Dispose(disposing);
            if (first && throwOnDispose)
            {
                throw new IOException("dispose failed");
            }
        }

        private async Task<int> Stall(CancellationToken cancellationToken)
        {
            var cancelled = new TaskCompletionSource<int>(TaskCreationOptions.RunContinuationsAsynchronously);
            using (cancellationToken.Register(() => cancelled.TrySetCanceled(cancellationToken)))
            {
                stalled.TrySetResult();
                return await await Task.WhenAny(released.Task, cancelled.Task);
            }
        }
    }
}
