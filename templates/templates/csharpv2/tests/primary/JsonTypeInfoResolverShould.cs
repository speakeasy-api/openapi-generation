#nullable enable
using Openapi.Models.Operations;
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using System;
using System.Collections.Generic;
using System.Numerics;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.Json.Serialization;
using System.Text.Json.Serialization.Metadata;
using Xunit;

public sealed class ResolverApplicationModel
{
    public long Count { get; set; }

    public AnyMapExtras? Extras { get; set; }
}

[JsonSerializable(typeof(ResolverApplicationModel))]
internal partial class ResolverApplicationContext : JsonSerializerContext
{
}

public sealed class ResolverApplicationUnionModel
{
    public string? Name { get; set; }

    public FormUnionObjectOrString? Value { get; set; }
}

[JsonSerializable(typeof(ResolverApplicationUnionModel))]
internal partial class ResolverApplicationUnionContext : JsonSerializerContext
{
}

[JsonSerializable(typeof(ResolverApplicationUnionModel))]
[JsonSerializable(typeof(FormUnionObject))]
internal partial class ResolverApplicationMemberContext : JsonSerializerContext
{
}

public class JsonTypeInfoResolverShould
{
    private static JsonSerializerOptions SdkFirst() =>
        new JsonSerializerOptions
        {
            TypeInfoResolver = JsonTypeInfoResolver.Combine(
                JsonSerialization.TypeInfoResolver,
                ResolverApplicationContext.Default),
        };

    private static JsonSerializerOptions ApplicationFirst() =>
        new JsonSerializerOptions
        {
            TypeInfoResolver = JsonTypeInfoResolver.Combine(
                ResolverApplicationContext.Default,
                JsonSerialization.TypeInfoResolver),
        };

    private static T Read<T>(JsonSerializerOptions options, string json) =>
        JsonSerializer.Deserialize(json, (JsonTypeInfo<T>)options.GetTypeInfo(typeof(T)))!;

    private static string Write<T>(JsonSerializerOptions options, T value) =>
        JsonSerializer.Serialize(value, (JsonTypeInfo<T>)options.GetTypeInfo(typeof(T)));

    private static void AssertJsonEqual(string expected, string actual) =>
        Assert.True(
            JsonNode.DeepEquals(JsonNode.Parse(expected), JsonNode.Parse(actual)),
            $"expected {expected}, got {actual}"
        );

    [Theory]
    [InlineData("12345678901234567890123")]
    [InlineData("\"2024-01-02T03:04:05+02:00\"")]
    public void WriteUnionMembersWithSdkConverters(string json)
    {
        var options = SdkFirst();

        var union = Read<UnionDateTimeBigIntJson>(options, json);

        AssertJsonEqual(JsonSerialization.Serialize(JsonSerialization.Deserialize<UnionDateTimeBigIntJson>(json)), Write(options, union));
    }

    [Fact]
    public void WriteStringWireUnionMember()
    {
        var options = SdkFirst();

        var union = Read<UnionBigIntStrDecimalJson>(options, "\"12345678901234567890123\"");

        Assert.Equal(BigInteger.Parse("12345678901234567890123"), union.Bigint);
        AssertJsonEqual("\"12345678901234567890123\"", Write(options, union));
    }

    [Fact]
    public void ReadObjectUnionMemberAsSdkValues()
    {
        var union = Read<InfectedWithAnyData>(SdkFirst(), "{\"foo\":[1,{\"a\":2.5}]}");

        var map = Assert.IsType<Dictionary<string, object?>>(union.Any);
        var list = Assert.IsType<List<object?>>(map["foo"]);
        Assert.Equal(1L, list[0]);
        Assert.Equal(2.5, Assert.IsType<Dictionary<string, object?>>(list[1])["a"]);
    }

    [Fact]
    public void ReadQuotedNumbersInSdkModelsOnly()
    {
        var options = SdkFirst();

        Assert.Equal(5, Read<Choice>(options, "{\"kind\":\"number\",\"number\":\"5\"}").NumberChoice?.Number);
        Assert.Throws<JsonException>(() => Read<ResolverApplicationModel>(options, "{\"Count\":\"3\"}"));
    }

    [Fact]
    public void KeepSdkContractsWhenCombinedFirst()
    {
        const string json = "{\"Count\":3,\"Extras\":{\"label\":\"l\",\"k\":{\"a\":1}}}";

        AssertJsonEqual(json, Write(SdkFirst(), Read<ResolverApplicationModel>(SdkFirst(), json)));
        Assert.Throws<JsonException>(() => Read<FilteredFields>(SdkFirst(), "{\"displayName\":null,\"requiredNullable\":null}"));
        AssertJsonEqual(
            "{\"Count\":3,\"Extras\":{\"label\":\"l\"}}",
            Write(ApplicationFirst(), Read<ResolverApplicationModel>(ApplicationFirst(), json)));
    }

    [Fact]
    public void KeepSdkContractsForUnionMembersOfDefaultModeApplicationContexts()
    {
        var options = new JsonSerializerOptions
        {
            TypeInfoResolver = JsonTypeInfoResolver.Combine(
                JsonSerialization.TypeInfoResolver,
                ResolverApplicationUnionContext.Default),
        };
        var value = FormUnionObjectOrString.CreateFormUnionObject(new FormUnionObject { Label = "l" });
        var json = "{\"Name\":\"n\",\"Value\":" + JsonSerialization.Serialize(value) + "}";

        AssertJsonEqual(json, Write(options, new ResolverApplicationUnionModel { Name = "n", Value = value }));
        Assert.Equal("l", Read<ResolverApplicationUnionModel>(options, json).Value?.FormUnionObject?.Label);
        Assert.Throws<JsonException>(() => Write(
            options,
            new ResolverApplicationUnionModel
            {
                Name = "n",
                Value = FormUnionObjectOrString.CreateFormUnionObject(new FormUnionObject { Label = null! }),
            }));
    }

    [Fact]
    public void KeepSdkContractsForUnionMembersTheApplicationContextDeclares()
    {
        var options = new JsonSerializerOptions
        {
            TypeInfoResolver = JsonTypeInfoResolver.Combine(
                JsonSerialization.TypeInfoResolver,
                ResolverApplicationMemberContext.Default),
        };

        Assert.Throws<JsonException>(() => Write(
            options,
            new ResolverApplicationUnionModel
            {
                Name = "n",
                Value = FormUnionObjectOrString.CreateFormUnionObject(new FormUnionObject { Label = null! }),
            }));
    }

    [Fact]
    public void ReadUnionMembersOfDefaultModeApplicationContextsThroughSdkContracts()
    {
        var json = "{\"Name\":\"n\",\"Value\":{\"label\":\"l\",\"count\":5}}";

        var read = JsonSerializer.Deserialize(json, ResolverApplicationUnionContext.Default.ResolverApplicationUnionModel)!;

        Assert.Equal("l", read.Value?.FormUnionObject?.Label);
        Assert.Equal(5, read.Value?.FormUnionObject?.Count);
    }

    private static JsonSerializerOptions CaseInsensitive() =>
        new JsonSerializerOptions
        {
            TypeInfoResolver = JsonSerialization.TypeInfoResolver,
            PropertyNameCaseInsensitive = true,
        };

    [Fact]
    public void ReadOpenUnionVariantWithDifferentlyCasedRequiredMember()
    {
        var union = Read<NestedObjectChoice>(
            CaseInsensitive(),
            "{\"VALUE\":{\"count\":1,\"name\":\"item\",\"extra\":true}}");

        Assert.NotNull(union.ObjectOrMapWrapper);
        Assert.Null(union.NamedItemWrapper);
        var item = union.ObjectOrMapWrapper.Value.CountedItem;
        Assert.NotNull(item);
        Assert.Equal(1, item.Count);
        Assert.Equal("item", item.Name);
    }

    [Fact]
    public void ReadClosedUnionVariantWithDifferentlyCasedRequiredMember()
    {
        var union = Read<FormUnionObjectOrString>(CaseInsensitive(), "{\"LABEL\":\"l\",\"count\":2}");

        Assert.Equal("l", union.FormUnionObject?.Label);
        Assert.Equal(2, union.FormUnionObject?.Count);
    }

    [Fact]
    public void ReadOpenDiscriminatedUnionWithDifferentlyCasedDiscriminator()
    {
        var union = Read<Choice>(CaseInsensitive(), "{\"KIND\":\"number\",\"number\":5}");

        Assert.Equal(5, union.NumberChoice?.Number);
    }

    [Fact]
    public void ReadClosedDiscriminatedUnionWithDifferentlyCasedDiscriminator()
    {
        var union = Read<UnionNullTaggedChoice>(CaseInsensitive(), "{\"KIND\":\"alpha\",\"value\":\"v\"}");

        Assert.Equal("v", union.UnionNullAlpha?.Value);
    }

    public static TheoryData<string> Configurations() => new TheoryData<string> { "sdk", "resolver", "sdk-first" };

    private static T ReadWith<T>(string configuration, string json) =>
        configuration switch
        {
            "sdk" => JsonSerialization.Deserialize<T>(json)!,
            "resolver" => Read<T>(new JsonSerializerOptions { TypeInfoResolver = JsonSerialization.TypeInfoResolver }, json),
            _ => Read<T>(SdkFirst(), json),
        };

    [Theory]
    [MemberData(nameof(Configurations))]
    public void ReadDateTimesNestedTwoCollectionsDeep(string configuration)
    {
        var lists = ReadWith<NestedDateTimeCollections>(configuration, "[[\"2024-01-02T03:04:05+02:00\"]]");
        var maps = ReadWith<NestedDateTimeCollections>(configuration, "{\"k\":[\"2024-01-02T03:04:05Z\"]}");
        var boolean = ReadWith<NestedDateTimeCollections>(configuration, "true");

        Assert.Equal("arrayOfArrayOfDateTime", lists.Type.Value);
        Assert.Equal(new DateTime(2024, 1, 2, 1, 4, 5, DateTimeKind.Utc), lists.ArrayOfArrayOfDateTime![0][0].ToUniversalTime());
        Assert.Equal("mapOfArrayOfDateTime", maps.Type.Value);
        Assert.Equal(new DateTime(2024, 1, 2, 3, 4, 5, DateTimeKind.Utc), maps.MapOfArrayOfDateTime!["k"][0].ToUniversalTime());
        Assert.Equal("boolean", boolean.Type.Value);
        Assert.True(boolean.Boolean);
    }

    [Theory]
    [MemberData(nameof(Configurations))]
    public void ReadDecimalsNestedTwoCollectionsDeep(string configuration)
    {
        var lists = ReadWith<NestedDecimalCollections>(configuration, "[[1.25]]");
        var maps = ReadWith<NestedDecimalCollections>(configuration, "{\"k\":[1.25]}");
        var boolean = ReadWith<NestedDecimalCollections>(configuration, "false");

        Assert.Equal("arrayOfArrayOfDecimal", lists.Type.Value);
        Assert.Equal(1.25m, lists.ArrayOfArrayOfDecimal![0][0]);
        Assert.Equal("mapOfArrayOfDecimal", maps.Type.Value);
        Assert.Equal(1.25m, maps.MapOfArrayOfDecimal!["k"][0]);
        Assert.Equal("boolean", boolean.Type.Value);
        Assert.False(boolean.Boolean);
    }

    [Theory]
    [MemberData(nameof(Configurations))]
    public void ReadBigIntegersNestedTwoCollectionsDeepWithSdkOptionsOnly(string configuration)
    {
        var big = BigInteger.Parse("12345678901234567890123");
        var lists = ReadWith<NestedBigIntCollections>(configuration, "[[12345678901234567890123]]");
        var maps = ReadWith<NestedBigIntCollections>(configuration, "{\"k\":[12345678901234567890123]}");
        var boolean = ReadWith<NestedBigIntCollections>(configuration, "true");

        if (configuration == "sdk")
        {
            Assert.Equal("arrayOfArrayOfBigint", lists.Type.Value);
            Assert.Equal(big, lists.ArrayOfArrayOfBigint![0][0]);
            Assert.Equal("mapOfArrayOfBigint", maps.Type.Value);
            Assert.Equal(big, maps.MapOfArrayOfBigint!["k"][0]);
        }
        else
        {
            Assert.Equal("UNKNOWN", lists.Type.Value);
            Assert.Equal("UNKNOWN", maps.Type.Value);
        }
        Assert.Equal("boolean", boolean.Type.Value);
        Assert.True(boolean.Boolean);
    }
}
