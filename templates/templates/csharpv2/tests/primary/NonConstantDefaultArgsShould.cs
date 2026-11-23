#nullable enable
using Openapi;
using Openapi.Models.Operations;
using Openapi.Models.Shared;
using System;
using System.Net.Http;
using System.Numerics;
using System.Threading.Tasks;
using Xunit;

public class NonConstantDefaultArgsShould
{
    private static readonly string BaseUri = $"{Helpers.HttpBinUrl}/anything";

    [Fact]
    public async Task SendOpenEnumDefaultsWhenOmitted()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.OpenEnumDefaultArgsAsync();

        var request = res.HttpMeta.Request;
        Assert.Equal($"{BaseUri}/openEnumDefaultArgs/fast?mode=fast&level=2", request.RequestUri!.OriginalString);
        Assert.Equal("fast", Header(request, "X-Mode"));
    }

    [Fact]
    public async Task SendOpenEnumArguments()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.OpenEnumDefaultArgsAsync(
            pathMode: DefaultArgMode.Standard,
            mode: DefaultArgMode.Of("turbo"),
            level: DefaultArgLevel.Three,
            xMode: DefaultArgMode.Standard
        );

        var request = res.HttpMeta.Request;
        Assert.Equal($"{BaseUri}/openEnumDefaultArgs/standard?mode=turbo&level=3", request.RequestUri!.OriginalString);
        Assert.Equal("standard", Header(request, "X-Mode"));
    }

    [Fact]
    public async Task SendDateAndBigIntegerDefaultsWhenOmitted()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.NonConstantDefaultArgsAsync();

        Assert.Equal(
            $"{BaseUri}/nonConstantDefaultArgs?day=2020-01-02&at=2020-01-01T00%3A00%3A00.0000000Z&count=10",
            res.HttpMeta.Request.RequestUri!.OriginalString
        );
    }

    [Fact]
    public async Task SendDateAndBigIntegerArguments()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.NonConstantDefaultArgsAsync(
            day: new DateOnly(2021, 3, 4),
            at: new DateTime(2021, 3, 4, 5, 6, 7, DateTimeKind.Utc),
            count: new BigInteger(42)
        );

        Assert.Equal(
            $"{BaseUri}/nonConstantDefaultArgs?day=2021-03-04&at=2021-03-04T05%3A06%3A07.0000000Z&count=42",
            res.HttpMeta.Request.RequestUri!.OriginalString
        );
    }

    [Fact]
    public async Task KeepRequiredDateArgumentOrder()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.RequiredDateArgsAsync(new DateOnly(2034, 5, 6), new DateOnly(2035, 6, 7));

        Assert.Equal(
            $"{BaseUri}/requiredDateArgs?from=2034-05-06&until=2035-06-07",
            res.HttpMeta.Request.RequestUri!.OriginalString
        );
    }

    [Fact]
    public async Task SendSchemaDefaultWhenGlobalIsNotConfigured()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.GlobalDefaultDayAsync();

        Assert.Equal(
            $"{BaseUri}/globalDefaultDay?globalDefaultDay=2020-01-02",
            res.HttpMeta.Request.RequestUri!.OriginalString
        );
    }

    [Fact]
    public async Task SendConfiguredGlobalOverSchemaDefault()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl, globalDefaultDay: new DateOnly(2031, 2, 3));

        var res = await sdk.GlobalDefaultDayAsync();

        Assert.Equal(
            $"{BaseUri}/globalDefaultDay?globalDefaultDay=2031-02-03",
            res.HttpMeta.Request.RequestUri!.OriginalString
        );
    }

    [Fact]
    public async Task SendArgumentOverConfiguredGlobal()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl, globalDefaultDay: new DateOnly(2031, 2, 3));

        var res = await sdk.GlobalDefaultDayAsync(globalDefaultDay: new DateOnly(2032, 3, 4));

        Assert.Equal(
            $"{BaseUri}/globalDefaultDay?globalDefaultDay=2032-03-04",
            res.HttpMeta.Request.RequestUri!.OriginalString
        );
    }

    [Fact]
    public async Task SendSchemaDefaultsWhenScalarGlobalsAreNotConfigured()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var omitted = await sdk.GlobalDefaultsAsync();
        var nulls = await sdk.GlobalDefaultsAsync(globalDefaultLabel: null, globalDefaultCount: null, globalDefaultShade: null);
        var request = await sdk.GlobalDefaultsRequestAsync(new GlobalDefaultsRequestRequest());

        Assert.Equal(
            $"{BaseUri}/globalDefaults?globalDefaultLabel=plain&globalDefaultCount=7&globalDefaultShade=blue",
            omitted.HttpMeta.Request.RequestUri!.OriginalString
        );
        Assert.Equal(omitted.HttpMeta.Request.RequestUri!.OriginalString, nulls.HttpMeta.Request.RequestUri!.OriginalString);
        Assert.Equal(
            $"{BaseUri}/globalDefaultsRequest?globalDefaultLabel=plain&globalDefaultCount=7&globalDefaultShade=blue",
            request.HttpMeta.Request.RequestUri!.OriginalString
        );
    }

    [Fact]
    public async Task SendConfiguredScalarGlobalsOverSchemaDefaults()
    {
        var sdk = new SDK(
            serverUrl: Helpers.HttpBinUrl,
            globalDefaultLabel: "fancy",
            globalDefaultCount: 3,
            globalDefaultShade: GlobalDefaultShade.Red
        );

        var omitted = await sdk.GlobalDefaultsAsync();
        var nulls = await sdk.GlobalDefaultsAsync(globalDefaultLabel: null, globalDefaultCount: null, globalDefaultShade: null);
        var request = await sdk.GlobalDefaultsRequestAsync(new GlobalDefaultsRequestRequest());

        Assert.Equal(
            $"{BaseUri}/globalDefaults?globalDefaultLabel=fancy&globalDefaultCount=3&globalDefaultShade=red",
            omitted.HttpMeta.Request.RequestUri!.OriginalString
        );
        Assert.Equal(omitted.HttpMeta.Request.RequestUri!.OriginalString, nulls.HttpMeta.Request.RequestUri!.OriginalString);
        Assert.Equal(
            $"{BaseUri}/globalDefaultsRequest?globalDefaultLabel=fancy&globalDefaultCount=3&globalDefaultShade=red",
            request.HttpMeta.Request.RequestUri!.OriginalString
        );
    }

    [Fact]
    public async Task SendScalarArgumentsOverConfiguredGlobals()
    {
        var sdk = new SDK(
            serverUrl: Helpers.HttpBinUrl,
            globalDefaultLabel: "fancy",
            globalDefaultCount: 3,
            globalDefaultShade: GlobalDefaultShade.Red
        );

        var arguments = await sdk.GlobalDefaultsAsync(globalDefaultLabel: "plain", globalDefaultCount: 0, globalDefaultShade: GlobalDefaultShade.Blue);
        var request = await sdk.GlobalDefaultsRequestAsync(new GlobalDefaultsRequestRequest()
        {
            GlobalDefaultLabel = "",
            GlobalDefaultCount = 0,
            GlobalDefaultShade = GlobalDefaultShade.Blue,
        });

        Assert.Equal(
            $"{BaseUri}/globalDefaults?globalDefaultLabel=plain&globalDefaultCount=0&globalDefaultShade=blue",
            arguments.HttpMeta.Request.RequestUri!.OriginalString
        );
        Assert.Equal(
            $"{BaseUri}/globalDefaultsRequest?globalDefaultLabel=&globalDefaultCount=0&globalDefaultShade=blue",
            request.HttpMeta.Request.RequestUri!.OriginalString
        );
    }

    private static string? Header(HttpRequestMessage request, string name) =>
        request.Headers.TryGetValues(name, out var values) ? string.Join(",", values) : null;
}
