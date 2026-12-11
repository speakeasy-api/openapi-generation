#nullable enable
using Company.Product.Feature.Subnamespace;
using Company.Product.Feature.Subnamespace.Models.Operations;
using System.Collections.Generic;
using System.Threading.Tasks;
using Xunit;

public class EmptyDefaultPathParameterShould
{
    private static readonly string FilesUri = $"{CommonHelpers.HttpBinUrl}/anything/pathParams/emptyDefault/s1/files";

    private static async Task<string> SentUri(ListEmptyDefaultPathFilesOptions? options)
    {
        var log = new List<CommonHelpers.RequestLogEntry>();
        var sdk = new SDK(apiKeyAuth: "Bearer testToken", serverUrl: CommonHelpers.HttpBinUrl, client: new CommonHelpers.RequestRecorderClient(log));

        await sdk.Parameters.ListEmptyDefaultPathFilesAsync("s1", options);

        return Assert.Single(log).RequestUri!.AbsoluteUri;
    }

    [Fact]
    public async Task OmitTheFinalSegmentWhenOptionsAreOmitted()
    {
        Assert.Equal(FilesUri, await SentUri(null));
    }

    [Fact]
    public async Task OmitTheFinalSegmentWhenPathIsNull()
    {
        Assert.Equal(FilesUri, await SentUri(new() { Path = null }));
    }

    [Fact]
    public async Task OmitTheFinalSegmentWhenPathIsEmpty()
    {
        Assert.Equal(FilesUri, await SentUri(new() { Path = "" }));
    }

    [Fact]
    public async Task AppendTheQueryToTheCollectionPath()
    {
        Assert.Equal($"{FilesUri}?page_size=10", await SentUri(new() { PageSize = 10 }));
    }

    [Fact]
    public async Task SendASuppliedPathAsTheFinalSegments()
    {
        Assert.Equal($"{FilesUri}/src/main.cs?page_size=10", await SentUri(new() { Path = "src/main.cs", PageSize = 10 }));
    }
}
