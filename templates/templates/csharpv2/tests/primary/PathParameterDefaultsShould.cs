#nullable enable
using Openapi;
using Openapi.Models.Operations;
using System.Collections.Generic;
using System.Net;
using System.Threading.Tasks;
using Xunit;

public class PathParameterDefaultsShould
{
    private static readonly string BaseUri = $"{Helpers.HttpBinUrl}/anything/pathParams/default";

    [Fact]
    public async Task SendSchemaDefaultsWhenArgumentsAreOmitted()
    {
        CommonHelpers.RecordTest("parameters-default-path-params");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Parameters.PathParameterDefaultAsync();

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal($"{BaseUri}/defaultString/enum/second", res.Res!.Url);
    }

    [Fact]
    public async Task SendSchemaDefaultWhenArgumentIsNull()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Parameters.PathParameterDefaultAsync(stringParam: null);

        Assert.Equal($"{BaseUri}/defaultString/enum/second", res.Res!.Url);
    }

    [Fact]
    public async Task SendSuppliedValues()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Parameters.PathParameterDefaultAsync("supplied", EnumParam.First);

        Assert.Equal($"{BaseUri}/supplied/enum/first", res.Res!.Url);
    }

    [Fact]
    public async Task SendSuppliedEmptyStringAsAnEmptySegment()
    {
        var log = new List<CommonHelpers.RequestLogEntry>();
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl, client: new CommonHelpers.RequestRecorderClient(log));

        await Record.ExceptionAsync(() => sdk.Parameters.PathParameterDefaultAsync(stringParam: ""));

        Assert.Equal($"{BaseUri}//enum/second", Assert.Single(log).RequestUri!.AbsoluteUri);
    }

    [Fact]
    public async Task JoinAServerUrlEndingInSlashWithASingleSlash()
    {
        var log = new List<CommonHelpers.RequestLogEntry>();
        var sdk = new SDK(client: new CommonHelpers.RequestRecorderClient(log));

        await Record.ExceptionAsync(() => sdk.Servers.SelectServerWithIDAsync(serverUrl: Helpers.HttpBinUrl + "/"));

        Assert.Equal($"{Helpers.HttpBinUrl}/anything/selectServerWithID", Assert.Single(log).RequestUri!.AbsoluteUri);
    }

    [Fact]
    public async Task JoinAServerUrlEndingInSlashWithAPathWithParameters()
    {
        var log = new List<CommonHelpers.RequestLogEntry>();
        var sdk = new SDK(client: new CommonHelpers.RequestRecorderClient(log));

        await Record.ExceptionAsync(() => sdk.Errors.StatusGetXSpeakeasyErrorsAsync(200, serverUrl: Helpers.HttpBinUrl + "/"));

        Assert.Equal($"{Helpers.HttpBinUrl}/errors/200", Assert.Single(log).RequestUri!.AbsoluteUri);
    }
}
