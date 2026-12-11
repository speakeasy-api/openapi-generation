using System.Net;
using System.Net.Http;
using System.Reflection;
using System.Threading;
using System.Threading.Tasks;
using Xunit;
using Openapi;
using Openapi.Utils;

public class CustomClientShould
{
    [Fact]
    public async Task CustomClientPost()
    {
        CommonHelpers.RecordTest("customclient-request-parameters-retained");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl, client: new Helpers.CustomHttpClient());

        var res = await sdk.CustomClient.CustomClientPostAsync(
            headerParam: "headerValue",
            pathParam: "pathValue",
            queryStringParam: "queryValue",
            simpleObject: Helpers.CreateSimpleObject()
        );

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal($"{Helpers.HttpBinUrl}/anything/customClient/pathValue?queryStringParam=queryValue", res.Res.Url);
        Assert.Equal("queryValue", res.Res.Args.QueryStringParam);
        Assert.Equal("headerValue", res.Res.Headers["Headerparam"]);
        Assert.Equal("someValue", res.Res.Headers["X-Custom-Header"]);
        Helpers.AssertSimpleObject(res.Res.Json);
    }

    [Fact]
    public async Task BuilderSendsThroughClientFromWithClient()
    {
        var client = new RecordingClient();
        var sdk = SDK.Builder().WithServerUrl("https://example.com").WithClient(client).Build();

        var res = await sdk.Retries.RetriesGetAsync(requestId: "builder-client");

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal(1, client.Requests);
    }

    [Fact]
    public void BuilderCreatesDefaultClientOnlyOnBuild()
    {
        var builder = SDK.Builder().WithServerUrl("https://example.com");

        Assert.Null(BuilderClient(builder));

        builder.Build();
        var first = BuilderClient(builder);
        builder.Build();

        Assert.IsType<DefaultHttpClient>(first);
        Assert.Same(first, BuilderClient(builder));
    }

    private static IDefaultHttpClient BuilderClient(SDK.SDKBuilder builder)
    {
        var field = typeof(SDK.SDKBuilder).GetField("_sdkConfig", BindingFlags.NonPublic | BindingFlags.Instance);
        return ((SDKConfig)field.GetValue(builder)).Client;
    }

    private sealed class RecordingClient : DefaultHttpClient
    {
        public int Requests { get; private set; }

        public override Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, SdkCancellationToken cancellationToken = default)
        {
            Requests++;
            return Task.FromResult(new HttpResponseMessage(HttpStatusCode.OK)
            {
                RequestMessage = request,
                Content = new StringContent("{\"retries\":0}", System.Text.Encoding.UTF8, "application/json")
            });
        }
    }
}
