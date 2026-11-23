#nullable enable
using Openapi;
using Openapi.Models.Operations;
using Openapi.Utils;
using System;
using System.Collections.Generic;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using Xunit;

public class UnionParametersAdditionalShould
{
    private sealed class RecordingHttpClient : IDefaultHttpClient
    {
        public List<HttpRequestMessage> Requests { get; } = new();

        public Task<HttpResponseMessage> SendAsync(
            HttpRequestMessage request,
            CancellationToken cancellationToken = default
        )
        {
            Requests.Add(request);
            return Task.FromResult(
                new HttpResponseMessage(HttpStatusCode.OK)
                {
                    RequestMessage = request,
                    Content = new StringContent(
                        "{\"args\":{\"strParam\":\"test3\",\"unionParam\":[]},\"url\":\"\"}",
                        Encoding.UTF8,
                        "application/json"
                    ),
                }
            );
        }

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request) =>
            Task.FromResult(request);
    }

    private static string DecodedQuery(HttpRequestMessage request) =>
        WebUtility.UrlDecode(request.RequestUri!.Query);

    private static string Header(HttpRequestMessage request, string name) =>
        string.Join(",", request.Headers.GetValues(name));

    [Theory]
    [InlineData("single", "?strParam=test3&unionParam=single")]
    [InlineData(null, "?strParam=test3&unionParam=test1&unionParam=test2")]
    public async Task SendFormQueryUnionAsTheVariantItHolds(string? str, string expectedQuery)
    {
        var client = new RecordingHttpClient();
        var sdk = new SDK(client: client);
        var union = str != null
            ? UnionParamFilter.CreateStr(str)
            : UnionParamFilter.CreateArrayOfStr(new List<string> { "test1", "test2" });

        await sdk.Parameters.FormQueryParamsUnionAsync("test3", union);

        Assert.Equal(expectedQuery, DecodedQuery(Assert.Single(client.Requests)));
    }

    [Fact]
    public async Task OmitUnsetFormQueryUnion()
    {
        var client = new RecordingHttpClient();
        var sdk = new SDK(client: client);

        await sdk.Parameters.FormQueryParamsUnionAsync("test3");

        Assert.Equal("?strParam=test3", DecodedQuery(Assert.Single(client.Requests)));
    }

    [Fact]
    public async Task SendHeaderUnionAsTheVariantItHolds()
    {
        var client = new RecordingHttpClient();
        var sdk = new SDK(client: client);
        var filter = UnionDeepObjectFilter.CreateNameFilter(new NameFilter { Name = "a" });

        await sdk.Parameters.UnionParamsAsync(UnionHeaderValue.CreateStr("plain"), filter);
        await sdk.Parameters.UnionParamsAsync(
            UnionHeaderValue.CreateArrayOfInteger(new List<long> { 1, 2 }),
            filter
        );
        await sdk.Parameters.UnionParamsAsync(
            UnionHeaderValue.CreateUnionHeaderObject(new UnionHeaderObject { Name = "n", Count = 3 }),
            filter
        );

        Assert.Equal(
            new[] { "plain", "1,2", "count,3,name,n" },
            client.Requests.Select(r => Header(r, "X-Union-Header"))
        );
    }

    [Fact]
    public async Task SendDeepObjectUnionAsTheObjectItHolds()
    {
        var client = new RecordingHttpClient();
        var sdk = new SDK(client: client);
        var header = UnionHeaderValue.CreateStr("h");

        await sdk.Parameters.UnionParamsAsync(
            header,
            UnionDeepObjectFilter.CreateNameFilter(new NameFilter { Name = "a" })
        );
        await sdk.Parameters.UnionParamsAsync(
            header,
            UnionDeepObjectFilter.CreateRangeFilter(new RangeFilter { Min = 1, Max = 9 })
        );

        Assert.Equal(
            new[] { "?filter[name]=a", "?filter[max]=9&filter[min]=1" },
            client.Requests.Select(DecodedQuery)
        );
    }
}
