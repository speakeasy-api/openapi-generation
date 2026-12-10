#nullable enable
using System;
using System.Collections.Generic;
using System.Net;
using System.Net.Http;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading;
using System.Threading.Tasks;
using Speakeasy.Client.Credentials;
using Speakeasy.Client.Credentials.Hooks.ClientCredentials;
using Speakeasy.Client.Credentials.Models.Components;
using Speakeasy.Client.Credentials.Utils;
using Xunit;

public class ClientCredentialsTokenResponseShould
{
    private const string TokenUrl = "/clientcredentials/token";

    [Theory]
    [InlineData("30")]
    [InlineData("\"30\"")]
    [InlineData("\" 30 \"")]
    [InlineData("30.9")]
    [InlineData("\"30.9\"")]
    [InlineData("3e1")]
    [InlineData("\"3e1\"")]
    [InlineData("60.99999999999999999")]
    [InlineData("\"60.99999999999999999\"")]
    public async Task RequestANewTokenWhenExpiresInIsWithinTheRefreshBuffer(string expiresIn)
    {
        var client = await AuthenticateTwiceAsync(expiresIn);

        Assert.Equal(2, client.TokenResponses.Count);
    }

    [Theory]
    [InlineData("3600")]
    [InlineData("\"3600\"")]
    [InlineData("\" 3600 \"")]
    [InlineData("3600.5")]
    [InlineData("3.6e3")]
    [InlineData("\"\"")]
    [InlineData("null")]
    public async Task ReuseTheTokenWhenExpiresInIsBeyondTheRefreshBufferOrEmpty(string expiresIn)
    {
        var client = await AuthenticateTwiceAsync(expiresIn);

        Assert.Single(client.TokenResponses);
    }

    [Theory]
    [InlineData("30.9", 30L)]
    [InlineData("\"30.9\"", 30L)]
    [InlineData("-30.9", -30L)]
    [InlineData("\"-30.9\"", -30L)]
    [InlineData("60.99999999999999999", 60L)]
    [InlineData("\"60.99999999999999999\"", 60L)]
    [InlineData("9223372036854775807.0", long.MaxValue)]
    [InlineData("\"9223372036854775807.0\"", long.MaxValue)]
    [InlineData("-9223372036854775808", long.MinValue)]
    [InlineData("3.6e3", 3600L)]
    [InlineData("\" 3600 \"", 3600L)]
    public void TruncateExpiresInTowardZero(string expiresIn, long expected)
    {
        Assert.Equal(expected, ReadExpiresIn(expiresIn));
    }

    [Theory]
    [InlineData("-9223372036854775809")]
    [InlineData("\"-9223372036854775809\"")]
    [InlineData("9223372036854775808")]
    [InlineData("\"9223372036854775808\"")]
    [InlineData("1e1000")]
    [InlineData("\"1e1000\"")]
    public void RejectExpiresInOutsideTheInt64Range(string expiresIn)
    {
        Assert.Throws<OverflowException>(() => ReadExpiresIn(expiresIn));
    }

    [Fact]
    public async Task RejectABooleanExpiresIn()
    {
        var client = new ExpiresInRewritingClient("true");
        var sdk = NewSdk(client);

        var ex = await Assert.ThrowsAsync<Exception>(() => sdk.Hooks.AuthenticatedRequestAsync(null));

        Assert.StartsWith("Failed to decode token response", ex.InnerException?.Message);
        Assert.Contains("\"expires_in\":true", Assert.Single(client.TokenResponses));
    }

    private static long? ReadExpiresIn(string expiresIn)
    {
        var json = $"{{\"access_token\":\"token\",\"token_type\":\"Bearer\",\"expires_in\":{expiresIn}}}";
        return JsonSerializer.Deserialize(json, ClientCredentialsHookJsonContext.Default.TokenResponse)!.ExpiresIn;
    }

    private static async Task<ExpiresInRewritingClient> AuthenticateTwiceAsync(string expiresIn)
    {
        var client = new ExpiresInRewritingClient(expiresIn);
        var sdk = NewSdk(client);

        var res = await sdk.Hooks.AuthenticatedRequestAsync(null);
        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);

        res = await sdk.Hooks.AuthenticatedRequestAsync(null);
        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);

        Assert.All(client.TokenResponses, body => Assert.Contains($"\"expires_in\":{expiresIn}", body));
        return client;
    }

    private static SDK NewSdk(SDKHttpClient client)
    {
        return new SDK(
            serverUrl: CommonHelpers.ApiTestServiceUrl,
            client: client,
            security: new Security()
            {
                ClientID = "speakeasy-sdks",
                ClientSecret = $"supersecret-{CommonHelpers.RandSeq(10)}",
                TokenURL = TokenUrl,
            }
        );
    }

    private sealed class ExpiresInRewritingClient : SDKHttpClient
    {
        private readonly string expiresIn;

        public ExpiresInRewritingClient(string expiresIn)
        {
            this.expiresIn = expiresIn;
        }

        public List<string> TokenResponses { get; } = new List<string>();

        public override async Task<HttpResponseMessage> SendAsync(HttpRequestMessage httpRequest, CancellationToken cancellationToken = default)
        {
            var response = await base.SendAsync(httpRequest, cancellationToken);
            if (httpRequest.RequestUri?.PathAndQuery != TokenUrl || !response.IsSuccessStatusCode)
            {
                return response;
            }

            var body = JsonNode.Parse(await response.Content.ReadAsStringAsync(cancellationToken))!;
            body["expires_in"] = JsonNode.Parse(expiresIn);
            var json = body.ToJsonString();
            TokenResponses.Add(json);
            response.Content = new StringContent(json, Encoding.UTF8, "application/json");
            return response;
        }
    }
}
