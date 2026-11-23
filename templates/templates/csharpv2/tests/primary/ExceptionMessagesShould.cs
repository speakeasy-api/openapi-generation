#nullable enable
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using System;
using System.Text.Json;
using Xunit;

public class ExceptionMessagesShould
{
    [Fact]
    public void NameOptionalNonNullablePropertyOnExplicitNull()
    {
        var ex = Assert.Throws<JsonException>(() =>
            JsonSerialization.Deserialize<ObjectWithOptionalTrueNullableFalseField>(
                "{\"id\":1,\"medicalRecord\":null}"
            )
        );

        Assert.StartsWith("Property 'medicalRecord' expects a non-null value but got null.", ex.Message);
    }

    [Fact]
    public void KeepRequiredWordingForRequiredNonNullablePropertyOnExplicitNull()
    {
        var ex = Assert.Throws<JsonException>(() =>
            JsonSerialization.Deserialize<ObjectWithOptionalFalseNullableFalseField>(
                "{\"id\":1,\"medicalRecord\":null}"
            )
        );

        Assert.StartsWith("Required property 'medicalRecord' expects a value but got null.", ex.Message);
    }

    [Fact]
    public void ThrowArgumentExceptionForUnknownEnumValue()
    {
        var ex = Assert.Throws<ArgumentException>(() => TypedObject2TypeExtension.ToEnum("bogus"));

        Assert.Equal("value", ex.ParamName);
        Assert.StartsWith("Unknown value bogus for enum TypedObject2Type", ex.Message);
    }

    [Fact]
    public void IncludeValueInUnionTypeArgumentException()
    {
        var ex = Assert.Throws<ArgumentException>(() => StringOrNumberType.FromString("bogus"));

        Assert.Equal("v", ex.ParamName);
        Assert.StartsWith("Invalid value 'bogus' for StringOrNumberType", ex.Message);
    }
}
