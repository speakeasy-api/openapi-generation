#nullable enable
using Openapi.Models;
using Openapi.Models.Errors;
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.Json.Serialization.Metadata;
using Xunit;

public class UnionScoringShould
{
    [Theory]
    [InlineData("{\"count\":1,\"name\":\"item\"}")]
    [InlineData("{\"count\":1,\"name\":\"item\",\"extra\":true}")]
    [InlineData("{\"count\":1,\"name\":\"item\",\"note\":\"note\",\"extra\":true}")]
    public void PreferDeclaredObjectOverFreeFormMap(string json)
    {
        var union = JsonSerialization.Deserialize<ObjectOrMap>(json)!;

        Assert.NotNull(union.CountedItem);
        Assert.Null(union.MapOfAny);
    }

    [Theory]
    [InlineData("{\"extra\":true}", "extra")]
    [InlineData("{\"NAME\":\"item\"}", "NAME")]
    public void UseFreeFormMapWithoutDeclaredMembers(string json, string key)
    {
        var union = JsonSerialization.Deserialize<ObjectOrMap>(json)!;

        Assert.Null(union.CountedItem);
        Assert.NotNull(union.MapOfAny);
        Assert.True(union.MapOfAny.ContainsKey(key));
        Assert.Equal(json, JsonSerialization.Serialize(union));
    }

    [Fact]
    public void PreferDeclaredObjectWithCaseInsensitiveNames()
    {
        var union = DeserializeCaseInsensitive<ObjectOrMap>("{\"NAME\":\"item\"}");

        Assert.NotNull(union.CountedItem);
        Assert.Equal("item", union.CountedItem.Name);
        Assert.Null(union.MapOfAny);
    }

    [Theory]
    [InlineData(
        "{\"value\":{\"count\":1,\"name\":\"old\",\"note\":\"obsolete\"},\"value\":{\"name\":\"item\"},\"alive\":true}",
        "{\"value\":{\"name\":\"item\"},\"alive\":true}",
        false
    )]
    [InlineData(
        "{\"value\":{\"count\":1,\"name\":\"old\",\"note\":\"obsolete\"},\"VALUE\":{\"name\":\"item\"},\"alive\":true}",
        "{\"value\":{\"name\":\"item\"},\"alive\":true}",
        true
    )]
    [InlineData(
        "{\"entries\":{\"key\":{\"count\":1,\"name\":\"old\",\"note\":\"obsolete\"},\"key\":{\"name\":\"item\"}},\"alive\":true}",
        "{\"entries\":{\"key\":{\"name\":\"item\"}},\"alive\":true}",
        false
    )]
    public void ScoreLastOccurrenceOfRepeatedKey(string json, string expected, bool caseInsensitive)
    {
        var union = caseInsensitive
            ? DeserializeCaseInsensitive<ItemContainerChoice>(json)
            : JsonSerialization.Deserialize<ItemContainerChoice>(json)!;

        Assert.NotNull(union.NamedItemContainer);
        Assert.Null(union.CountedItemContainer);
        Assert.True(JsonNode.DeepEquals(JsonNode.Parse(expected), JsonNode.Parse(JsonSerialization.Serialize(union))));
    }

    [Fact]
    public void KeepDistinctMapKeysWithCaseInsensitivePropertyNames()
    {
        var union = DeserializeCaseInsensitive<ItemContainerChoice>(
            "{\"entries\":{\"key\":{\"count\":1,\"name\":\"first\",\"note\":\"note\"},\"KEY\":{\"name\":\"second\"}},\"alive\":true}"
        );

        Assert.NotNull(union.CountedItemContainer);
        Assert.NotNull(union.CountedItemContainer.Entries);
        Assert.Equal("first", union.CountedItemContainer.Entries["key"].Name);
        Assert.Equal("second", union.CountedItemContainer.Entries["KEY"].Name);
    }

    [Theory]
    [InlineData("{\"name\":\"item\",\"extra\":true}", false, 1)]
    [InlineData("{\"name\":\"item\",\"extra\":true}", true, 1)]
    [InlineData("{\"name\":\"item\",\"extra\":true,\"extra\":false}", false, 1)]
    [InlineData("{\"name\":\"item\",\"extra\":true,\"extra\":false}", true, 1)]
    [InlineData("{\"name\":\"item\",\"extra\":true,\"EXTRA\":false}", false, 2)]
    [InlineData("{\"name\":\"item\",\"extra\":true,\"EXTRA\":false}", true, 1)]
    [InlineData("{\"name\":\"item\",\"extra\":true,\"other\":false}", false, 2)]
    [InlineData("{\"name\":\"item\",\"extra\":true,\"other\":false}", true, 2)]
    public void CountDistinctUndeclaredNames(string json, bool caseInsensitive, int overflow)
    {
        using var document = JsonDocument.Parse(json);
        var options = new JsonSerializerOptions(JsonOptions.SerializerOptions)
        {
            PropertyNameCaseInsensitive = caseInsensitive,
        };

        var score = UnionScoring.Score(document.RootElement, options.GetTypeInfo(typeof(CountedItem)), options);

        Assert.Equal(overflow, score.Overflow);
        Assert.Equal(1, score.Matched);
        Assert.Equal(2, score.Missing);
        Assert.Equal(0, score.Unknown);
    }

    [Theory]
    [InlineData(false)]
    [InlineData(true)]
    public void KeepSelectedVariantWhenUndeclaredNameRepeats(bool caseInsensitive)
    {
        var json = "{\"value\":{\"name\":\"item\",\"note\":\"note\"},\"alive\":true}";
        var repeated = "{\"value\":{\"name\":\"item\",\"note\":\"note\",\"note\":\"note\"},\"alive\":true}";
        var original = caseInsensitive
            ? DeserializeCaseInsensitive<ItemContainerChoice>(json)
            : JsonSerialization.Deserialize<ItemContainerChoice>(json)!;
        var duplicate = caseInsensitive
            ? DeserializeCaseInsensitive<ItemContainerChoice>(repeated)
            : JsonSerialization.Deserialize<ItemContainerChoice>(repeated)!;

        Assert.NotNull(original.NamedItemContainer);
        Assert.Null(original.CountedItemContainer);
        Assert.NotNull(duplicate.NamedItemContainer);
        Assert.Null(duplicate.CountedItemContainer);
        var serialized = JsonSerialization.Serialize(duplicate);
        Assert.True(JsonNode.DeepEquals(JsonNode.Parse(JsonSerialization.Serialize(original)), JsonNode.Parse(serialized)));
        var roundTrip = JsonSerialization.Deserialize<ItemContainerChoice>(serialized)!;
        Assert.NotNull(roundTrip.NamedItemContainer);
        Assert.Null(roundTrip.CountedItemContainer);
        Assert.Equal(serialized, JsonSerialization.Serialize(roundTrip));
    }

    [Fact]
    public void IgnoreNonSerializableMetadataInScore()
    {
        using var document = JsonDocument.Parse("{\"HttpMeta\":true}");
        var options = JsonOptions.SerializerOptions;
        var typeInfo = options.GetTypeInfo(typeof(ErrorType1Payload));
        var score = UnionScoring.Score(document.RootElement, typeInfo, options);

        Assert.Equal(0, score.Matched);
        Assert.Equal(1, score.Overflow);
        Assert.Equal(1, score.Missing);
    }

    [Fact]
    public void CountMatchesInNestedUnionVariant()
    {
        var union = JsonSerialization.Deserialize<NestedObjectChoice>(
            "{\"value\":{\"count\":1,\"name\":\"item\",\"extra\":true}}"
        )!;

        Assert.NotNull(union.ObjectOrMapWrapper);
        Assert.Null(union.NamedItemWrapper);
        Assert.NotNull(union.ObjectOrMapWrapper.Value.CountedItem);
    }

    [Fact]
    public void SelectListWhoseDiscriminatedUnionMapsTheItems()
    {
        var content = JsonSerialization.Deserialize<ActivityOrContentList>("[{\"type\":\"text\",\"message\":\"a\"}]")!;
        var activity = JsonSerialization.Deserialize<ActivityOrContentList>("[{\"type\":\"note\",\"text\":\"a\"}]")!;

        Assert.Null(content.ArrayOfActivityStep);
        Assert.NotNull(content.ArrayOfSimpleContent);
        Assert.Equal("a", Assert.Single(content.ArrayOfSimpleContent).TextContent?.Message);
        Assert.Null(activity.ArrayOfSimpleContent);
        Assert.NotNull(activity.ArrayOfActivityStep);
        Assert.Equal("a", Assert.Single(activity.ArrayOfActivityStep).ActivityNote?.Text);
    }

    [Fact]
    public void ScoreDiscriminatedUnionByTheVariantItsDiscriminatorSelects()
    {
        using var document = JsonDocument.Parse("{\"type\":\"text\",\"message\":\"a\",\"extra\":true}");
        var options = JsonOptions.SerializerOptions;

        var mapped = UnionScoring.Score(document.RootElement, options.GetTypeInfo(typeof(SimpleContent)), options);
        var unmapped = UnionScoring.Score(document.RootElement, options.GetTypeInfo(typeof(ActivityStep)), options);

        Assert.Equal(0, mapped.Unknown);
        Assert.Equal(2, mapped.Matched);
        Assert.Equal(1, mapped.Overflow);
        Assert.Equal(1, unmapped.Unknown);
        Assert.Equal(0, unmapped.Matched);
    }

    [Theory]
    [InlineData("[{\"kind\":\"box\",\"item\":true}]")]
    [InlineData("[{\"kind\":\"box\",\"item\":{\"step\":{\"type\":\"text\"}}}]")]
    public void AvoidListWhoseDiscriminatedVariantHoldsUnknownValue(string json)
    {
        var union = JsonSerialization.Deserialize<EnvelopeOrRecordList>(json)!;

        Assert.Null(union.ArrayOfEnvelope);
        Assert.NotNull(union.ArrayOfEnvelopeRecord);
        Assert.Equal("box", Assert.Single(union.ArrayOfEnvelopeRecord).Kind);
    }

    [Fact]
    public void SelectListWhoseDiscriminatedVariantHoldsKnownValues()
    {
        var union = JsonSerialization.Deserialize<EnvelopeOrRecordList>(
            "[{\"kind\":\"box\",\"item\":{\"step\":{\"type\":\"note\",\"text\":\"a\"}}}]"
        )!;

        Assert.Null(union.ArrayOfEnvelopeRecord);
        Assert.NotNull(union.ArrayOfEnvelope);
        var box = Assert.Single(union.ArrayOfEnvelope).EnvelopeBox;
        Assert.Equal("a", box?.Item.EnvelopeStepHolder?.Step.ActivityNote?.Text);
    }

    [Fact]
    public void ScoreSelectedVariantThatIsAnUndiscriminatedUnionByItsValue()
    {
        var json = "{\"type\":\"a\",\"value\":\"x\"}";
        using var document = JsonDocument.Parse(json);
        var options = JsonOptions.SerializerOptions;
        var value = JsonSerialization.Deserialize<NestedDiscUnion>(json)!;

        var score = UnionScoring.Score(document.RootElement, options.GetTypeInfo(typeof(NestedDiscUnion)), options, value);

        Assert.NotNull(value.TypeA?.TypeA1);
        Assert.Equal(0, score.Unknown);
        Assert.Equal(2, score.Matched);
        Assert.Equal(0, score.Missing);
    }

    [Fact]
    public void ScoreDiscriminatedVariantWithCaseInsensitiveDiscriminatorName()
    {
        var json = "{\"TYPE\":\"a\",\"value\":\"x\"}";
        using var document = JsonDocument.Parse(json);
        var options = new JsonSerializerOptions(JsonOptions.SerializerOptions)
        {
            PropertyNameCaseInsensitive = true,
        };
        var value = DeserializeCaseInsensitive<NestedDiscUnion>(json);

        var score = UnionScoring.Score(document.RootElement, options.GetTypeInfo(typeof(NestedDiscUnion)), options, value);

        Assert.NotNull(value.TypeA?.TypeA1);
        Assert.Equal(0, score.Unknown);
        Assert.Equal(2, score.Matched);
    }

    private static T DeserializeCaseInsensitive<T>(string json)
    {
        var options = new JsonSerializerOptions(JsonOptions.SerializerOptions)
        {
            PropertyNameCaseInsensitive = true,
        };
        var typeInfo = (JsonTypeInfo<T>)options.GetTypeInfo(typeof(T));
        return JsonSerializer.Deserialize(json, typeInfo)!;
    }
}
