#nullable enable
using Openapi;
using System.Collections.Generic;
using System.Threading.Tasks;
using Xunit;

public class JsonEncodedScalarParametersShould
{
    private static readonly string BaseUri = $"{Helpers.HttpBinUrl}/anything/jsonEncodedParams";

    private static (SDK Sdk, List<CommonHelpers.RequestLogEntry> Log) Recording()
    {
        var log = new List<CommonHelpers.RequestLogEntry>();
        return (new SDK(serverUrl: Helpers.HttpBinUrl, client: new CommonHelpers.RequestRecorderClient(log)), log);
    }

    [Fact]
    public async Task SendAnArrayQueryParameterAsJson()
    {
        var (sdk, log) = Recording();

        await Record.ExceptionAsync(() => sdk.JsonEncodedArrayQueryParamAsync(new List<int> { 1, 2 }));

        Assert.Equal($"{BaseUri}/array?ids=%5B1%2C2%5D", Assert.Single(log).RequestUri!.AbsoluteUri);
    }

    [Fact]
    public async Task SendAStringQueryParameterAsAJsonString()
    {
        var (sdk, log) = Recording();

        await Record.ExceptionAsync(() => sdk.JsonEncodedStringQueryParamAsync("ab"));

        Assert.Equal($"{BaseUri}/string?name=%22ab%22", Assert.Single(log).RequestUri!.AbsoluteUri);
    }

    [Fact]
    public async Task SendValueTypeParametersAsJson()
    {
        var (sdk, log) = Recording();

        await Record.ExceptionAsync(() => sdk.JsonEncodedValueTypeParamsAsync(7, true, 42));

        Assert.Equal($"{BaseUri}/values/7?flag=true&limit=42", Assert.Single(log).RequestUri!.AbsoluteUri);
    }

    [Fact]
    public async Task OmitAnUnsetNullableValueTypeQueryParameter()
    {
        var (sdk, log) = Recording();

        await Record.ExceptionAsync(() => sdk.JsonEncodedValueTypeParamsAsync(7, false));

        Assert.Equal($"{BaseUri}/values/7?flag=false", Assert.Single(log).RequestUri!.AbsoluteUri);
    }
}
