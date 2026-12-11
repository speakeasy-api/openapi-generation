#nullable enable
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using System.Text.Json.Nodes;
using Xunit;
using IndexModel = Openapi.Models.Shared.Index;

public class UnionMemberNamedIndexShould
{
    private static void AssertJsonEqual(string expected, string actual) =>
        Assert.True(
            JsonNode.DeepEquals(JsonNode.Parse(expected), JsonNode.Parse(actual)),
            $"expected {expected}, got {actual}"
        );

    [Theory]
    [InlineData("""{"undiscriminated":{"kind":"index","position":3}}""")]
    [InlineData("""{"undiscriminated":"three"}""")]
    public void RoundTripUndiscriminatedUnionWithIndexMember(string json)
    {
        var value = JsonSerialization.Deserialize<IndexMemberUnions>(json)!;

        if (value.Undiscriminated!.Type == IndexUndiscriminatedUnionType.Index)
        {
            Assert.Equal(3L, value.Undiscriminated.Index!.Position);
        }
        else
        {
            Assert.Equal(IndexUndiscriminatedUnionType.Str, value.Undiscriminated.Type);
            Assert.Equal("three", value.Undiscriminated.Str);
        }
        AssertJsonEqual(json, JsonSerialization.Serialize(value));
    }

    [Fact]
    public void RoundTripDiscriminatedUnionWithIndexMember()
    {
        const string json = """{"discriminated":{"kind":"index","position":4}}""";

        var value = JsonSerialization.Deserialize<IndexMemberUnions>(json)!;

        Assert.Equal(IndexDiscriminatedUnionType.Index, value.Discriminated!.Type);
        Assert.Equal(4L, value.Discriminated.Index!.Position);
        AssertJsonEqual(json, JsonSerialization.Serialize(value));
    }

    [Fact]
    public void SerializeIndexMemberCreatedThroughFactory()
    {
        var value = new IndexMemberUnions
        {
            Undiscriminated = IndexUndiscriminatedUnion.CreateIndex(new IndexModel { Position = 1 }),
            Discriminated = IndexDiscriminatedUnion.CreateLabel(new IndexLabel { Name = "n" }),
        };

        AssertJsonEqual(
            """{"undiscriminated":{"kind":"index","position":1},"discriminated":{"kind":"label","name":"n"}}""",
            JsonSerialization.Serialize(value)
        );
    }
}
