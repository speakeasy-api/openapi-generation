#nullable enable
using Openapi;
using System.Net.Http;
using System.Threading.Tasks;
using Xunit;

public class GlobalsLocationMismatchAdditionalShould
{
    private static readonly string BaseUri = $"{Helpers.HttpBinUrl}/anything/globals/locationMismatch";

    private static SDK NewSdk() =>
        new SDK(
            serverUrl: Helpers.HttpBinUrl,
            globalQueryParam: "global-query",
            globalHiddenHeaderParam: "global-header",
            globalOptionalPathParam: "global-path"
        );

    [Fact]
    public async Task IgnoreGlobalsDeclaredInAnotherLocation()
    {
        var res = await NewSdk().Globals.GlobalsLocationMismatchGetAsync(
            globalQueryParam: "local-query",
            globalHiddenHeaderParam: "local-header"
        );

        AssertSent(res.HttpMeta.Request, $"{BaseUri}/local-query/local-header");
    }

    [Fact]
    public async Task SendLocalQueryParameterNamedLikePathGlobal()
    {
        var res = await NewSdk().Globals.GlobalsLocationMismatchGetAsync(
            globalQueryParam: "local-query",
            globalHiddenHeaderParam: "local-header",
            globalOptionalPathParam: "local-path"
        );

        AssertSent(res.HttpMeta.Request, $"{BaseUri}/local-query/local-header?globalOptionalPathParam=local-path");
    }

    private static void AssertSent(HttpRequestMessage request, string uri)
    {
        Assert.Equal(uri, request.RequestUri!.OriginalString);
        Assert.False(request.Headers.Contains("globalHiddenHeaderParam"));
    }
}
