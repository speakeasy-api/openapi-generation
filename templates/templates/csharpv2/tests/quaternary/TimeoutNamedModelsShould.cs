#nullable enable
using Company.Product.Feature.Subnamespace;
using Company.Product.Feature.Subnamespace.Models.Shared;
using TimeSpan = Company.Product.Feature.Subnamespace.Models.Shared.TimeSpan;
using Xunit;

public class TimeoutNamedModelsShould
{
    [Fact]
    public void CoexistWithTheSdkTimeout()
    {
        var timeout = System.TimeSpan.FromSeconds(5);

        var sdk = SDK.Builder().WithApiKeyAuth("token").WithTimeout(timeout).Build();

        Assert.Equal(timeout, sdk.SDKConfiguration.Timeout);
        Assert.Equal(5, new TimeSpan { Seconds = 5 }.Seconds);
        Assert.Equal("slow", new RequestTimeout { Reason = "slow" }.Reason);
    }
}
