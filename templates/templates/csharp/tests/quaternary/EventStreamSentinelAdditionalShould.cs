#nullable enable
using System;
using System.Collections.Generic;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using Company.Product.Feature.Subnamespace;
using Company.Product.Feature.Subnamespace.Models.Operations;
using Company.Product.Feature.Subnamespace.Models.Shared;
using Company.Product.Feature.Subnamespace.Utils;
using Company.Product.Feature.Subnamespace.Utils.Sse;
using Xunit;

public class EventStreamSentinelAdditionalShould
{
    private sealed class StaticEventStreamClient : ISDKHttpClient
    {
        private readonly string _body;

        public StaticEventStreamClient(string body)
        {
            _body = body;
        }

        public Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken? cancellationToken = null)
        {
            return Task.FromResult(new HttpResponseMessage(HttpStatusCode.OK)
            {
                RequestMessage = request,
                Content = new StringContent(_body, Encoding.UTF8, "text/event-stream"),
            });
        }

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request)
        {
            return Task.FromResult(request);
        }
    }

    private static async Task ReadWithNext(EventStream<ChatCompletionEvent> stream, List<ChatCompletionEvent> events)
    {
        ChatCompletionEvent? e;
        while ((e = await stream.Next()) != null)
        {
            events.Add(e);
        }
    }

    private static async Task ReadWithForeach(EventStream<ChatCompletionEvent> stream, List<ChatCompletionEvent> events)
    {
        await foreach (var e in stream)
        {
            events.Add(e);
        }
    }

    private static readonly Func<EventStream<ChatCompletionEvent>, List<ChatCompletionEvent>, Task>[] Readers = { ReadWithNext, ReadWithForeach };

    [Theory]
    [InlineData("data: {\"content\":\"Hello\"}\n\ndata: {\"content\":\" world\"}\n\n", new[] { "Hello", " world" })]
    [InlineData("data: {\"content\":\"Hello\"}\n\ndata: {\"con", new[] { "Hello" })]
    [InlineData("data: {\"content\":\"Hello\"}\n\ndata: {\"content\":\" world\"}\n", new[] { "Hello", " world" })]
    [InlineData("data: {\"content\":\"Hello\"}\n\ndata: [DONE]\n", new[] { "Hello" })]
    public async Task EndWithoutErrorBeforeSentinel(string body, string[] expectedContents)
    {
        foreach (var read in Readers)
        {
            var sdk = new SDK(apiKeyAuth: "token", client: new StaticEventStreamClient(body));
            var res = await sdk.Eventstreams.ChatSkipSentinelAsync(new ChatSkipSentinelRequestBody { Prompt = "Print test content" });
            Assert.NotNull(res.ChatCompletionEvent);

            var events = new List<ChatCompletionEvent>();
            using var stream = res.ChatCompletionEvent!;
            await read(stream, events);

            Assert.Equal(expectedContents, events.Select(e => e.Data.Content));
            Assert.True(stream.IsClosed);
        }
    }
}
