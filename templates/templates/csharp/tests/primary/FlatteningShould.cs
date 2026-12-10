using Xunit;
using Openapi;
using Openapi.Models.Operations;
using Openapi.Models.Shared;
using System.Threading.Tasks;
using System.Net;

public class FlatteningShould
{
    [Fact]
    public async Task ComponentBodyAndParamNoConflict()
    {
        CommonHelpers.RecordTest("flattening-component-body-and-param-no-conflict");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Flattening.ComponentBodyAndParamNoConflictAsync(
            "param test",
            Helpers.CreateSimpleObject()
        );

        Assert.NotNull(res);
        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal("param test", res.Res.Args["paramStr"]);
        Helpers.AssertSimpleObject(res.Res.Json);
    }

    [Fact]
    public async Task ComponentBodyAndParamConflict()
    {
        CommonHelpers.RecordTest("flattening-component-body-and-param-conflict");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Flattening.ComponentBodyAndParamConflictAsync(
            simpleObject: Helpers.CreateSimpleObject(),
            str: "param test"
        );

        Assert.NotNull(res);
        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal("param test", res.Res.Args["str"]);
        Helpers.AssertSimpleObject(res.Res.Json);
    }

    [Fact]
    public async Task InlineBodyAndParamConflict()
    {
        CommonHelpers.RecordTest("flattening-inline-body-and-param-conflict");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Flattening.InlineBodyAndParamConflictAsync(
            requestBody: new InlineBodyAndParamConflictRequestBody() { Str = "body test" },
            str: "param test"
        );

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal("param test", res.Res.Args["str"]);
        Assert.Equal("body test", res.Res.Json.Str);
    }

    [Fact]
    public async Task InlineBodyAndParamNoConflict()
    {
        CommonHelpers.RecordTest("flattening-inline-body-and-param-no-conflict");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Flattening.InlineBodyAndParamNoConflictAsync(
            requestBody: new InlineBodyAndParamNoConflictRequestBody() { BodyStr = "body test" },
            paramStr: "param test"
        );

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal("param test", res.Res.Args["paramStr"]);
        Assert.Equal("body test", res.Res.Json.BodyStr);
    }

    [Fact]
    public async Task ConflictingParams()
    {
        CommonHelpers.RecordTest("flattening-conflicting-params");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Flattening.ConflictingParamsAsync("pathParam", "queryParam");

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Contains("/pathParam?", res.Res.Url);
        Assert.Equal("queryParam", res.Res.Args["str"]);
    }

    [Fact]
    public async Task RequiredBodyAllOptional()
    {
        CommonHelpers.RecordTest("flattening-required-body-all-optional");

        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Flattening.RequiredBodyAllOptionalAsync(new ObjWithOptionalProperties()
        {
            OptStr = "body test",
            OptInt = 1,
        });
        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal("body test", res.Res.Json.OptStr);
        Assert.Equal(1, res.Res.Json.OptInt);
    }

}
