using System;
using System.Collections.Generic;
using System.Net;
using System.Threading.Tasks;
using Openapi;
using Openapi.Utils;
using Xunit;

public partial class ParametersAllowReservedShould
{
    private const string Reserved = ":/?#[]@!$&'()*+,;=";

    // The reserved set prefixed with an unreserved chunk that contains a
    // space, so the wire assertions also prove an unsafe unreserved character
    // still percent-encodes (space -> %20) while reserved characters pass through.
    private const string ReservedWithSpace = "abc 123" + Reserved;

    [Fact]
    public async Task PathEncoding()
    {
        CommonHelpers.RecordTest("parameters-path-encoding");

        var log = new List<CommonHelpers.RequestLogEntry>();
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl, client: new CommonHelpers.RequestRecorderClient(log));

        var res = await sdk.Parameters.PathEncodingAsync(
            ReservedWithSpace,
            ReservedWithSpace
        );

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Single(log);

        // param1 percent-encodes every reserved character; param2 carries them raw
        // except the ? and # delimiters, while the space still becomes %20.
        Assert.Equal(
            Helpers.HttpBinUrl
                + "/anything/pathencoding/abc%20123%3A%2F%3F%23%5B%5D%40%21%24%26%27%28%29%2A%2B%2C%3B%3D"
                + "/abc%20123:/%3F%23[]@!$&'()*+,;=",
            log[0].RequestUri!.AbsoluteUri
        );
    }

    [Fact]
    public async Task QueryEncoding()
    {
        CommonHelpers.RecordTest("parameters-query-encoding");

        var log = new List<CommonHelpers.RequestLogEntry>();
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl, client: new CommonHelpers.RequestRecorderClient(log));

        var res = await sdk.Parameters.QueryEncodingAsync(ReservedWithSpace);

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Single(log);
        Assert.Equal(
            Helpers.HttpBinUrl + "/anything/queryencoding?param1=abc%20123:/?%23[]@!$&'()*+,;=",
            log[0].RequestUri!.AbsoluteUri
        );
    }

    [Theory]
    [InlineData(URLBuilder.PathReservedChars, Reserved, ":/%3F%23[]@!$&'()*+,;=")]
    [InlineData(URLBuilder.QueryReservedChars, Reserved, ":/?%23[]@!$&'()*+,;=")]
    [InlineData(URLBuilder.QueryReservedChars, "a b", "a%20b")]
    [InlineData(URLBuilder.QueryReservedChars, "100%", "100%25")]
    [InlineData(URLBuilder.QueryReservedChars, "a%2Fb", "a%252Fb")]
    [InlineData(URLBuilder.QueryReservedChars, "\u00e9\u2603", "%C3%A9%E2%98%83")]
    [InlineData(URLBuilder.QueryReservedChars, "plain-_.~", "plain-_.~")]
    public void EscapeExceptReservedHandlesEachCharacterClass(string reservedChars, string input, string expected)
    {
        Assert.Equal(expected, URLBuilder.EscapeExceptReserved(input, reservedChars));
    }
}
