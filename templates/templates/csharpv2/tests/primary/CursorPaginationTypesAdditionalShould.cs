#nullable enable
using Openapi;
using Openapi.Models.Operations;
using Openapi.Models.Shared;
using Openapi.Utils;
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Numerics;
using System.Text;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
using Xunit;

public class CursorPaginationTypesAdditionalShould
{
    private sealed class QueuedHttpClient : IDefaultHttpClient
    {
        private readonly Queue<string> _responses;

        public QueuedHttpClient(params string[] responses)
        {
            _responses = new Queue<string>(responses);
        }

        public List<(Uri Uri, string? Body)> Requests { get; } = new();

        public async Task<HttpResponseMessage> SendAsync(
            HttpRequestMessage request,
            CancellationToken cancellationToken = default
        )
        {
            var body = request.Content == null ? null : await request.Content.ReadAsStringAsync();
            Requests.Add((request.RequestUri!, body));
            return new HttpResponseMessage(HttpStatusCode.OK)
            {
                RequestMessage = request,
                Content = new StringContent(_responses.Dequeue(), Encoding.UTF8, "application/json"),
            };
        }

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request) =>
            Task.FromResult(request);
    }

    private static string QueryValue(Uri uri, string name) =>
        uri.Query.TrimStart('?')
            .Split('&')
            .Select(pair => pair.Split('='))
            .Where(kv => kv[0] == name)
            .Select(kv => WebUtility.UrlDecode(kv[1]))
            .Single();

    [Fact]
    public async Task SendDateTimeCursorReadFromResponse()
    {
        var client = new QueuedHttpClient(
            "{\"next\":\"2024-01-02T03:04:05Z\",\"items\":[1]}",
            "{\"items\":[2]}"
        );
        var sdk = new SDK(client: client);

        var res = await sdk.Pagination.PaginationCursorDateTimeAsync();
        var next = await res.Next!();

        Assert.NotNull(next);
        Assert.Equal(
            new DateTime(2024, 1, 2, 3, 4, 5, DateTimeKind.Utc),
            DateTime.Parse(
                QueryValue(client.Requests[1].Uri, "cursor"),
                CultureInfo.InvariantCulture,
                DateTimeStyles.AdjustToUniversal
            )
        );
        Assert.Null(await next!.Next!());
    }

    [Fact]
    public async Task SendEnumCursorReadFromResponse()
    {
        var client = new QueuedHttpClient("{\"next\":2,\"items\":[1]}", "{\"items\":[2]}");
        var sdk = new SDK(client: client);

        var res = await sdk.Pagination.PaginationCursorEnumAsync();
        var next = await res.Next!();

        Assert.NotNull(next);
        Assert.Equal("2", QueryValue(client.Requests[1].Uri, "cursor"));
    }

    [Fact]
    public async Task SendBigIntegerBodyCursorReadFromResponse()
    {
        var client = new QueuedHttpClient(
            "{\"next\":123456789012345678901,\"items\":[1]}",
            "{\"items\":[2]}"
        );
        var sdk = new SDK(client: client);

        var res = await sdk.Pagination.PaginationCursorBigIntBodyAsync(
            new PaginationCursorBigIntBodyRequestBody()
        );
        var next = await res.Next!();

        Assert.NotNull(next);
        using var sent = JsonDocument.Parse(client.Requests[1].Body!);
        Assert.Equal(
            BigInteger.Parse("123456789012345678901", CultureInfo.InvariantCulture),
            BigInteger.Parse(sent.RootElement.GetProperty("cursor").GetRawText(), CultureInfo.InvariantCulture)
        );
    }

    [Fact]
    public async Task StopWhenDateTimeCursorIsNull()
    {
        var client = new QueuedHttpClient("{\"next\":null,\"items\":[1]}");
        var sdk = new SDK(client: client);

        var res = await sdk.Pagination.PaginationCursorDateTimeAsync();

        Assert.Null(await res.Next!());
        Assert.Single(client.Requests);
    }
}
