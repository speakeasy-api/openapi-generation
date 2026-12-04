#nullable enable
using System;
using System.Collections.Generic;
using System.Net;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using Openapi;
using Openapi.Utils;
using Xunit;

public class ParametersAllowReservedShould
{
    [Fact]
    public void ReplaceParametersEscapesStructuralDelimiters()
    {
        var parameters = new Dictionary<string, string> { ["value"] = ":/?#[]@!$&'()*+,;=" };
        var allowReservedNames = new HashSet<string> { "value" };

        Assert.Equal(
            "/:/%3F%23[]@!$&'()*+,;=",
            URLBuilder.ReplaceParameters("/{value}", parameters, allowReservedNames)
        );
    }

    [Fact]
    public void SerializeQueryParamsEscapesFragmentDelimiter()
    {
        const string value = ":/?#[]@!$&'()*+,;= é%2F";
        var queryParams = new Dictionary<string, List<string>> { ["value"] = new List<string> { value, value } };
        var allowReservedPositions = new Dictionary<string, HashSet<int>> { ["value"] = new HashSet<int> { 1 } };
        const string expectedOrdinary = "value=%3A%2F%3F%23%5B%5D%40!%24%26%27()*%2B%2C%3B%3D+%C3%A9%252F";
        const string expectedReserved = "value=:/?%23[]@!$&'()*+,;=%20%C3%A9%252F";

        Assert.Equal(
            expectedOrdinary + "&" + expectedReserved,
            URLBuilder.SerializeQueryParams(queryParams, allowReservedPositions)
        );
    }

    [Fact]
    public async Task PathEncodingPreservesRequestUriComponents()
    {
        const string value = "a/b?c#d é%2F";
        var client = new CapturingClient();
        var sdk = new SDK(serverUrl: "https://example.com", client: client);

        await sdk.Parameters.PathEncodingAsync(value, value);

        var uri = Assert.IsType<Uri>(client.RequestUri);
        Assert.Equal("/anything/pathencoding/a%2Fb%3Fc%23d%20%C3%A9%252F/a/b%3Fc%23d%20%C3%A9%252F", uri.AbsolutePath);
        Assert.Empty(uri.Query);
        Assert.Empty(uri.Fragment);
    }

    [Fact]
    public async Task QueryEncodingPreservesRequestUriComponents()
    {
        var client = new CapturingClient();
        var sdk = new SDK(serverUrl: "https://example.com", client: client);

        await sdk.Parameters.QueryEncodingAsync("a/b?c#d é%2F");

        var uri = Assert.IsType<Uri>(client.RequestUri);
        Assert.Equal("/anything/queryencoding", uri.AbsolutePath);
        Assert.Equal("?param1=a/b?c%23d%20%C3%A9%252F", uri.Query);
        Assert.Empty(uri.Fragment);
    }

    private sealed class CapturingClient : DefaultHttpClient
    {
        public Uri? RequestUri { get; private set; }

        public override Task<HttpResponseMessage> SendAsync(
            HttpRequestMessage request,
            CancellationToken? cancellationToken = null
        )
        {
            RequestUri = request.RequestUri;
            return Task.FromResult(new HttpResponseMessage(HttpStatusCode.OK)
            {
                RequestMessage = request,
                Content = new StringContent("{\"url\":\"https://example.com\"}", System.Text.Encoding.UTF8, "application/json"),
            });
        }
    }
}
