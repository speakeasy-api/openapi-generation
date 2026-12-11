#nullable enable
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using System;
using System.Text.Json.Nodes;
using System.Text.Json.Serialization.Metadata;
using Xunit;
using Time = Openapi.Models.Date.Time;

public class ScalarNamedModelShould
{
    private static void AssertJsonEqual(string expected, string actual) =>
        Assert.True(
            JsonNode.DeepEquals(JsonNode.Parse(expected), JsonNode.Parse(actual)),
            $"expected {expected}, got {actual}"
        );

    [Fact]
    public void RoundTripScalarNamedModelNextToDateTimeUnion()
    {
        const string withScalar = """{"time":{"zone":"UTC"},"moment":"2020-01-02T03:04:05Z"}""";
        const string withModel = """{"time":{"zone":"CET"},"moment":{"label":"noon"}}""";

        var scalar = JsonSerialization.Deserialize<ScalarNamedModelHolder>(withScalar)!;
        var model = JsonSerialization.Deserialize<ScalarNamedModelHolder>(withModel)!;

        Assert.Equal("UTC", scalar.Time!.Zone);
        Assert.Equal(new DateTime(2020, 1, 2, 3, 4, 5, DateTimeKind.Utc), scalar.Moment!.DateTime);
        Assert.Equal("CET", model.Time!.Zone);
        Assert.Equal("noon", model.Moment!.MomentLabel!.Label);
        AssertJsonEqual("""{"time":{"zone":"UTC"},"moment":"2020-01-02T03:04:05.0000000Z"}""", JsonSerialization.Serialize(scalar));
        AssertJsonEqual(withModel, JsonSerialization.Serialize(model));
    }

    [Fact]
    public void ResolveSeparateModelAndScalarContracts()
    {
        Assert.Equal(JsonTypeInfoKind.Object, JsonOptions.GetTypeInfo<Time>().Kind);
        Assert.Equal(JsonTypeInfoKind.None, JsonOptions.GetTypeInfo<DateTime>().Kind);
    }
}
