#nullable enable
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Net.Sockets;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using Openapi;
using Openapi.Models.Operations;
using Openapi.Models.Shared;
using Openapi.Utils;
using Openapi.Utils.Sse;
using Xunit;

public class EventStreamSentinelAdditionalShould
{
    private sealed class StaticEventStreamClient : IDefaultHttpClient
    {
        private readonly HttpContent _body;

        public StaticEventStreamClient(HttpContent body)
        {
            _body = body;
        }

        public Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, SdkCancellationToken cancellationToken = default)
        {
            return Task.FromResult(new HttpResponseMessage(HttpStatusCode.OK)
            {
                RequestMessage = request,
                Content = _body,
            });
        }

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request)
        {
            return Task.FromResult(request);
        }
    }

    private sealed class BlockingReadStream : MemoryStream
    {
        private readonly TaskCompletionSource<bool> _readBlocked = new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously);
        private readonly bool _cancelledReadThrowsIOException;

        public BlockingReadStream(string contents, bool cancelledReadThrowsIOException = false) : base(Encoding.UTF8.GetBytes(contents))
        {
            _cancelledReadThrowsIOException = cancelledReadThrowsIOException;
        }

        public Task ReadBlocked => _readBlocked.Task;

        public override ValueTask<int> ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default)
        {
            return Position < Length
                ? base.ReadAsync(buffer, cancellationToken)
                : new ValueTask<int>(BlockUntilCancelled(cancellationToken));
        }

        public override Task<int> ReadAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken)
        {
            return Position < Length
                ? base.ReadAsync(buffer, offset, count, cancellationToken)
                : BlockUntilCancelled(cancellationToken);
        }

        private async Task<int> BlockUntilCancelled(CancellationToken cancellationToken)
        {
            _readBlocked.TrySetResult(true);
            try
            {
                await Task.Delay(Timeout.Infinite, cancellationToken);
            }
            catch (OperationCanceledException) when (_cancelledReadThrowsIOException)
            {
                throw new IOException("The read was aborted.");
            }
            return 0;
        }
    }

    private static Task<Compat.EventStreamReader<ChatCompletionEvent>> OpenStream(string body)
    {
        return OpenStream(new StringContent(body, Encoding.UTF8, "text/event-stream"));
    }

    private static async Task<Compat.EventStreamReader<ChatCompletionEvent>> OpenStream(HttpContent body)
    {
        var sdk = new SDK(client: new StaticEventStreamClient(body));
        var res = await sdk.Eventstreams.ChatSkipSentinelAsync(new ChatSkipSentinelRequestBody { Prompt = "Print test content" });
        Assert.NotNull(res.ChatCompletionEvent);
        return Compat.Events(res.ChatCompletionEvent)!;
    }

    private static async Task ReadWithNext(Compat.EventStreamReader<ChatCompletionEvent> stream, List<ChatCompletionEvent> events, CancellationToken cancellationToken)
    {
        ChatCompletionEvent? e;
        while ((e = await stream.Next(cancellationToken)) != null)
        {
            events.Add(e);
        }
    }

    private static async Task ReadWithForeach(Compat.EventStreamReader<ChatCompletionEvent> stream, List<ChatCompletionEvent> events, CancellationToken cancellationToken)
    {
        await foreach (var e in stream.WithCancellation(cancellationToken))
        {
            events.Add(e);
        }
    }

    private static async Task ReadWithNextWithoutToken(Compat.EventStreamReader<ChatCompletionEvent> stream, List<ChatCompletionEvent> events, CancellationToken cancellationToken)
    {
        ChatCompletionEvent? e;
        while ((e = await stream.Next()) != null)
        {
            events.Add(e);
        }
    }

    private static Task ReadWithNextAndNoneToken(Compat.EventStreamReader<ChatCompletionEvent> stream, List<ChatCompletionEvent> events, CancellationToken cancellationToken)
    {
        return ReadWithNext(stream, events, CancellationToken.None);
    }

    private static readonly Func<Compat.EventStreamReader<ChatCompletionEvent>, List<ChatCompletionEvent>, CancellationToken, Task>[] Readers = { ReadWithNext, ReadWithForeach };

    [Theory]
    [InlineData("data: {\"content\":\"Hello\"}\n\ndata: {\"content\":\" world\"}\n\n", new[] { "Hello", " world" }, false)]
    [InlineData("data: {\"content\":\"Hello\"}\n\ndata: {\"con", new[] { "Hello" }, false)]
    [InlineData("data: {\"content\":\"Hello\"}\n\ndata: {\"content\":\" world\"}\n", new[] { "Hello" }, false)]
    [InlineData("data: {\"content\":\"Hello\"}\n\ndata: [DONE]\n", new[] { "Hello" }, true)]
    public async Task TruncatedBeforeSentinel(string body, string[] expectedContents, bool complete)
    {
        CommonHelpers.RecordTest("event-stream-truncated-before-sentinel");

        foreach (var read in Readers)
        {
            var events = new List<ChatCompletionEvent>();
            using var stream = await OpenStream(body);

            if (complete)
            {
                await read(stream, events, CancellationToken.None);
            }
            else
            {
                await Assert.ThrowsAsync<EndOfStreamException>(() => read(stream, events, CancellationToken.None));
            }

            Assert.Equal(expectedContents, events.Select(e => e.Data.Content));
            Assert.True(stream.IsClosed);
        }
    }

    [Theory]
    [InlineData(false)]
    [InlineData(true)]
    public async Task CancelledReadBeforeSentinel(bool cancelledReadThrowsIOException)
    {
        foreach (var read in Readers)
        {
            using var cts = new CancellationTokenSource();
            var body = new BlockingReadStream("data: {\"content\":\"Hello\"}\n\n", cancelledReadThrowsIOException);
            var content = new StreamContent(body);
            content.Headers.ContentType = new System.Net.Http.Headers.MediaTypeHeaderValue("text/event-stream");
            using var stream = await OpenStream(content);

            var events = new List<ChatCompletionEvent>();
            var reading = read(stream, events, cts.Token);
            await body.ReadBlocked.WaitAsync(TimeSpan.FromSeconds(10));
            cts.Cancel();

            var ex = await Assert.ThrowsAnyAsync<OperationCanceledException>(() => reading.WaitAsync(TimeSpan.FromSeconds(10)));
            Assert.Equal(cts.Token, ex.CancellationToken);
            if (cancelledReadThrowsIOException)
            {
                Assert.IsAssignableFrom<IOException>(ex.InnerException);
            }
            Assert.Equal(new[] { "Hello" }, events.Select(e => e.Data.Content));
            Assert.True(stream.IsClosed);
        }
    }

    private static async Task ServeBodyShorterThanContentLength(TcpListener listener, string body)
    {
        using var peer = await listener.AcceptTcpClientAsync();
        using var stream = peer.GetStream();
        using var reader = new StreamReader(stream, Encoding.ASCII, false, 1024, true);
        var requestBodyLength = 0;
        string? header;
        while (!string.IsNullOrEmpty(header = await reader.ReadLineAsync()))
        {
            if (header.StartsWith("Content-Length:", StringComparison.OrdinalIgnoreCase))
            {
                requestBodyLength = int.Parse(header.Substring("Content-Length:".Length).Trim());
            }
        }
        Assert.Equal(requestBodyLength, await reader.ReadBlockAsync(new char[requestBodyLength], 0, requestBodyLength));

        var response = Encoding.ASCII.GetBytes(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n" +
            $"Content-Length: {body.Length + 100}\r\nConnection: close\r\n\r\n{body}");
        await stream.WriteAsync(response, 0, response.Length);
    }

    [Fact]
    public async Task ResponseBodyEndedBeforeContentLength()
    {
        foreach (var read in Readers.Append(ReadWithNextWithoutToken).Append(ReadWithNextAndNoneToken))
        {
            var listener = new TcpListener(IPAddress.Loopback, 0);
            listener.Start();
            try
            {
                var serving = ServeBodyShorterThanContentLength(listener, "data: {\"content\":\"Hello\"}\n\n");
                var sdk = new SDK();
                var res = await sdk.Eventstreams.ChatSkipSentinelAsync(
                    new ChatSkipSentinelRequestBody { Prompt = "Print test content" },
                    serverUrl: $"http://127.0.0.1:{((IPEndPoint)listener.LocalEndpoint).Port}");
                await serving;

                var events = new List<ChatCompletionEvent>();
                using var stream = Compat.Events(res.ChatCompletionEvent)!;
                using var cts = new CancellationTokenSource();
                var ex = await Assert.ThrowsAsync<EndOfStreamException>(() => read(stream, events, cts.Token));

                Assert.IsAssignableFrom<IOException>(ex.InnerException);
                Assert.Single(events);
                Assert.Equal("Hello", events[0].Data.Content);
                Assert.True(stream.IsClosed);
            }
            finally
            {
                listener.Stop();
            }
        }
    }
}
