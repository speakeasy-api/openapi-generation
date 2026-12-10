#nullable enable
using Company.Product.Feature.Subnamespace;
using Action = Company.Product.Feature.Subnamespace.Models.Operations.Action;
using Index = Company.Product.Feature.Subnamespace.Models.Shared.Index;
using Path = Company.Product.Feature.Subnamespace.Models.Shared.Path;
using System.Collections.Generic;
using System.Threading.Tasks;
using Xunit;

public class SystemTypeNamedParametersShould
{
    [Fact]
    public async Task SendTheRequiredParameters()
    {
        var log = new List<CommonHelpers.RequestLogEntry>();
        var sdk = new SDK(apiKeyAuth: "Bearer testToken", serverUrl: CommonHelpers.HttpBinUrl, client: new CommonHelpers.RequestRecorderClient(log));

        await sdk.Parameters.GetSystemTypeNamedParametersAsync(Action.Disable, Index.Last, Path.Absolute);

        Assert.Equal(
            $"{CommonHelpers.HttpBinUrl}/anything/systemTypeNames/disable?index=last&path=absolute",
            Assert.Single(log).RequestUri!.AbsoluteUri
        );
    }
}
