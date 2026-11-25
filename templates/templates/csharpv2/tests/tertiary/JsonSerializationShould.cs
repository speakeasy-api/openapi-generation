#nullable enable
using No_Security.API;
using No_Security.API.Models.Errors;
using No_Security.API.Models.Shared;
using No_Security.API.Utils.Json;
using System.Text.Json;
using System.Text.Json.Serialization;
using System.Text.Json.Serialization.Metadata;
using System.Threading.Tasks;
using Xunit;

public sealed class ApplicationShapeModel
{
    public string? Name { get; set; }

    public ShapeHolderOrLabel? Value { get; set; }
}

[JsonSerializable(typeof(ApplicationShapeModel))]
internal partial class ApplicationShapeContext : JsonSerializerContext
{
}

public class JsonSerializationShould
{
    private const string ValidCircle = "{\"kind\":\"circle\",\"radius\":1}";
    private const string CircleMissingRadius = "{\"kind\":\"circle\"}";
    private const string ConstObject1MissingImageUrl = "{\"tag\":\"tag1\"}";

    [Fact]
    public void ValidateStrictlyWhenResponseValidationIsLenient()
    {
        Assert.Throws<JsonException>(() => JsonSerialization.Deserialize<AirShipment>("{}"));
        Assert.Throws<JsonException>(() => JsonSerialization.Deserialize<AirShipment>("{\"flightNumber\":null}"));
    }

    [Fact]
    public void ResolveStrictAndResponseContractsFromTheirOwnOptions()
    {
        Assert.Equal(1.0, Compat.DeserializeJson<ImplicitConversionCircle>(ValidCircle).Radius);
        Assert.Equal(1.0, JsonSerialization.Deserialize<ImplicitConversionCircle>(ValidCircle)!.Radius);

        foreach (var type in new[] { typeof(ImplicitConversionCircle), typeof(ConstDiscriminatedOneOf), typeof(ConstObject1) })
        {
            Assert.Same(JsonOptions.SerializerOptions, JsonOptions.SerializerOptions.GetTypeInfo(type).Options);
            Assert.Same(JsonOptions.StrictSerializerOptions, JsonOptions.StrictSerializerOptions.GetTypeInfo(type).Options);
        }
    }

    [Fact]
    public void RejectMalformedOpenUnionVariantAfterResponseReadsAndKeepItInResponseReads()
    {
        Assert.Equal(1.0, Compat.DeserializeJson<ImplicitConversionCircle>(ValidCircle).Radius);

        Assert.Throws<JsonException>(() => JsonSerialization.Deserialize<ConstDiscriminatedOneOf>(ConstObject1MissingImageUrl));
        AssertResponseKeepsConstObject1(Compat.DeserializeJson<ConstDiscriminatedOneOf>(ConstObject1MissingImageUrl));
    }

    [Fact]
    public void KeepMalformedClosedUnionVariantInResponseReadsAfterStrictReads()
    {
        Assert.Equal(1.0, JsonSerialization.Deserialize<ImplicitConversionCircle>(ValidCircle)!.Radius);
        Assert.Throws<JsonException>(() => JsonSerialization.Deserialize<ImplicitConversionShape>(CircleMissingRadius));

        var shape = Compat.DeserializeJson<ImplicitConversionShape>(CircleMissingRadius);

        Assert.Equal(ImplicitConversionShapeType.Circle, shape.Type);
        Assert.Equal(0.0, shape.ImplicitConversionCircle!.Radius);
    }

    [Fact]
    public void ReadUnionMembersStrictlyThroughApplicationContextsCombinedFirst()
    {
        var options = new JsonSerializerOptions
        {
            TypeInfoResolver = JsonTypeInfoResolver.Combine(ApplicationShapeContext.Default, JsonSerialization.TypeInfoResolver),
        };

        var valid = JsonSerializer.Deserialize<ApplicationShapeModel>("{\"Value\":{\"shape\":" + ValidCircle + "}}", options)!;
        Assert.Equal(1.0, valid.Value!.ShapeHolder!.Shape!.ImplicitConversionCircle!.Radius);
        Assert.Throws<JsonException>(() => JsonSerializer.Deserialize<ApplicationShapeModel>("{\"Value\":{\"shape\":" + CircleMissingRadius + "}}", options));
    }

    [Fact]
    public void KeepStrictAndResponseReadsApartWhenInterleaved()
    {
        for (var i = 0; i < 3; i++)
        {
            Assert.Equal(1.0, Compat.DeserializeJson<ImplicitConversionCircle>(ValidCircle).Radius);
            Assert.Throws<JsonException>(() => JsonSerialization.Deserialize<ConstDiscriminatedOneOf>(ConstObject1MissingImageUrl));
            AssertResponseKeepsConstObject1(Compat.DeserializeJson<ConstDiscriminatedOneOf>(ConstObject1MissingImageUrl));
            Assert.Equal(1.0, JsonSerialization.Deserialize<ImplicitConversionCircle>(ValidCircle)!.Radius);
            Assert.Throws<JsonException>(() => JsonSerialization.Deserialize<ImplicitConversionNested>(CircleMissingRadius));
            AssertResponseKeepsShapeCircle(Compat.DeserializeJson<ImplicitConversionNested>(CircleMissingRadius));
        }
    }

    [Fact]
    public void RejectUndiscriminatedUnionWhoseDiscriminatedMemberMissesRequiredProperty()
    {
        Assert.Throws<JsonException>(() => JsonSerialization.Deserialize<ImplicitConversionNested>(CircleMissingRadius));
        AssertResponseKeepsShapeCircle(Compat.DeserializeJson<ImplicitConversionNested>(CircleMissingRadius));
    }

    [Fact]
    public void RejectDiscriminatedUnionVariantMissingRequiredPropertyThroughTypeInfoResolver()
    {
        var options = new JsonSerializerOptions { TypeInfoResolver = JsonSerialization.TypeInfoResolver };
        var typeInfo = (JsonTypeInfo<ConstDiscriminatedOneOf>)options.GetTypeInfo(typeof(ConstDiscriminatedOneOf));

        Assert.Throws<JsonException>(() => JsonSerializer.Deserialize(ConstObject1MissingImageUrl, typeInfo));
        AssertResponseKeepsConstObject1(Compat.DeserializeJson<ConstDiscriminatedOneOf>(ConstObject1MissingImageUrl));
    }

    [Theory]
    [InlineData("{\"tag\":\"tag99\"}")]
    [InlineData("{\"tag\":null}")]
    public void KeepUnknownDiscriminatorOfOpenUnionUnknownInStrictAndResponseReads(string json)
    {
        Assert.True(JsonSerialization.Deserialize<ConstDiscriminatedOneOf>(json)!.IsUnknown());
        Assert.True(Compat.DeserializeJson<ConstDiscriminatedOneOf>(json).IsUnknown());
    }

    [Fact]
    public async Task ThrowTypedErrorOfMalformedErrorUnionResponseAfterStrictReads()
    {
        Assert.Throws<JsonException>(
            () => JsonSerialization.Deserialize<ErrorUnionDiscriminatedPostResponseBody>("{\"tag\":\"tag1\",\"error\":{\"message\":\"boom\"}}")
        );

        var ex = await Assert.ThrowsAsync<TaggedError1>(() => new SDK().Errors.GetMalformedErrorUnionResponseAsync());

        Assert.Null(ex.Payload.Error);
        Assert.NotNull(ex.DeserializationException);
    }

    private static void AssertResponseKeepsConstObject1(ConstDiscriminatedOneOf union)
    {
        Assert.False(union.IsUnknown());
        Assert.NotNull(union.ConstObject1);
        Assert.Null(union.ConstObject1!.ImageURL);
    }

    private static void AssertResponseKeepsShapeCircle(ImplicitConversionNested nested)
    {
        Assert.Equal(ImplicitConversionNestedType.ImplicitConversionShape, nested.Type);
        Assert.Equal(0.0, nested.ImplicitConversionShape!.ImplicitConversionCircle!.Radius);
    }
}
