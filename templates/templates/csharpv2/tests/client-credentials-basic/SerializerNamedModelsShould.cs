#nullable enable
using Speakeasy.Client.Credentials.Models.Components;
using Xunit;

public class SerializerNamedModelsShould
{
    [Fact]
    public void CoexistWithTheSdkSerializer()
    {
        Assert.Equal("compact", new JsonSerializer { Format = "compact" }.Format);
        Assert.Equal("invalid", new JsonException { Reason = "invalid" }.Reason);
    }
}
