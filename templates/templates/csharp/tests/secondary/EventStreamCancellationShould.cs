#nullable enable
using System;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using HoistedSecurity;
using HoistedSecurity.Utils;
using Xunit;

public class EventStreamCancellationShould
{
    private static readonly TimeSpan Deadline = TimeSpan.FromSeconds(10);

    [Theory]
    [InlineData(false, false)]
    [InlineData(true, false)]
    [InlineData(false, true)]
    [InlineData(true, true)]
    public async Task CancelDuringPendingEventStreamReadStopsTheStream(bool viaEnumerator, bool throwOnDispose)
    {
        var body = new StallingStream("data: first\n\n", throwOnDispose);
        var sdk = new SDK(client: new StubClient(body));
        using var cts = new CancellationTokenSource();

        var stream = await sdk.Eventstreams.TextAsync(cancellationToken: cts.Token);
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
        if (throwOnDispose)
        {
            Assert.IsType<IOException>(error.InnerException);
        }
    }

    private sealed class StubClient : ISDKHttpClient
    {
        private readonly Stream body;

        public StubClient(Stream body)
        {
            this.body = body;
        }

        public Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken? cancellationToken = null)
        {
            var response = new HttpResponseMessage(HttpStatusCode.OK) { Content = new StreamContent(body) };
            response.Content.Headers.ContentType = new MediaTypeHeaderValue("text/event-stream");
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
            released.TrySetException(throwOnDispose ? new IOException("abandoned read fault") : new ObjectDisposedException(nameof(StallingStream)));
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
