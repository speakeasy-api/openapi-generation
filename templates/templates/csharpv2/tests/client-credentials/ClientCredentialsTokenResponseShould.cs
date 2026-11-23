#nullable enable
using System.Collections.Generic;
using System.Globalization;
using System.Net;
using System.Net.Http;
using System.Text;
using System.Text.Json.Nodes;
using System.Threading;
using System.Threading.Tasks;
using Speakeasy.Client.Credentials;
using Speakeasy.Client.Credentials.Models.Components;
using Speakeasy.Client.Credentials.Utils;
using Xunit;

public class ClientCredentialsTokenResponseShould
{
    [Fact]
    public async Task AcceptExpiresInSentAsString()
    {
        const string tokenUrl = "/clientcredentials/token?expires_in=90";
        var client = new StringExpiresInClient(tokenUrl);
        var sdk = new SDK(
            serverUrl: CommonHelpers.ApiTestServiceUrl,
            client: client,
            security: new Security()
            {
                ClientID = "speakeasy-sdks",
                ClientSecret = $"supersecret-{CommonHelpers.RandSeq(10)}",
                TokenURL = tokenUrl,
            }
        );

        var res = await sdk.Hooks.AuthenticatedRequestAsync(null);
        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);

        res = await sdk.Hooks.AuthenticatedRequestAsync(null);
        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);

        var tokenResponse = Assert.Single(client.TokenResponses);
        Assert.Contains("\"expires_in\":\"90\"", tokenResponse);
    }

    private sealed class StringExpiresInClient : SDKHttpClient
    {
        private readonly string tokenUrl;

        public StringExpiresInClient(string tokenUrl)
        {
            this.tokenUrl = tokenUrl;
        }

        public List<string> TokenResponses { get; } = new List<string>();

        public override async Task<HttpResponseMessage> SendAsync(HttpRequestMessage httpRequest, CancellationToken cancellationToken = default)
        {
            var response = await base.SendAsync(httpRequest, cancellationToken);
            if (httpRequest.RequestUri?.PathAndQuery != tokenUrl || !response.IsSuccessStatusCode)
            {
                return response;
            }

            var body = JsonNode.Parse(await response.Content.ReadAsStringAsync(cancellationToken))!;
            body["expires_in"] = body["expires_in"]!.GetValue<long>().ToString(CultureInfo.InvariantCulture);
            var json = body.ToJsonString();
            TokenResponses.Add(json);
            response.Content = new StringContent(json, Encoding.UTF8, "application/json");
            return response;
        }
    }
}
