#nullable enable
using System;
using System.Globalization;
using System.Text.Json;
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using Xunit;

public class OpenEnumValuesShould
{
    [Fact]
    public void KeepStringValuesLimitedToDeclaredInstances()
    {
        var known = Color.Values();
        Assert.All(known, value => Assert.Same(value, Color.Of(value.Value)));

        for (var i = 0; i < 10000; i++)
        {
            var text = "unknown-" + i.ToString(CultureInfo.InvariantCulture);
            var value = JsonSerialization.Deserialize<Color>("\"" + text + "\"")!;
            Assert.Equal(text, value.Value);
            Assert.False(value.IsKnown());
            Assert.Equal("\"" + text + "\"", JsonSerialization.Serialize(value));
        }

        Assert.Equal(known, Color.Values());
        Assert.All(Color.Values(), value => Assert.True(value.IsKnown()));
    }

    [Fact]
    public void KeepNumericValuesLimitedToDeclaredInstances()
    {
        var known = HeroWidth.Values();
        Assert.All(known, value => Assert.Same(value, HeroWidth.Of(value.Value)));

        for (long i = 100000; i < 110000; i++)
        {
            var json = i.ToString(CultureInfo.InvariantCulture);
            var value = JsonSerialization.Deserialize<HeroWidth>(json)!;
            Assert.Equal(i, value.Value);
            Assert.False(value.IsKnown());
            Assert.Equal(json, JsonSerialization.Serialize(value));
        }

        Assert.Equal(known, HeroWidth.Values());
        Assert.All(HeroWidth.Values(), value => Assert.True(value.IsKnown()));
    }

    [Theory]
    [InlineData("720.0", 720L)]
    [InlineData("7.2E2", 720L)]
    [InlineData("-0.0", 0L)]
    [InlineData("9007199254740993.0", 9007199254740993L)]
    [InlineData("9007199254740993e0", 9007199254740993L)]
    [InlineData("9223372036854775807.0", long.MaxValue)]
    [InlineData("-9223372036854775808.0", long.MinValue)]
    public void ReadIntegralDecimalAndExponentSpellingsExactly(string json, long expected)
    {
        var value = JsonSerialization.Deserialize<HeroWidth>(json)!;
        Assert.Equal(expected, value.Value);

        var serialized = JsonSerialization.Serialize(value);
        Assert.Equal(expected.ToString(CultureInfo.InvariantCulture), serialized);
        Assert.Equal(value, JsonSerialization.Deserialize<HeroWidth>(serialized));
    }

    [Theory]
    [InlineData("720.5")]
    [InlineData("1.0000000000000001")]
    [InlineData("9007199254740993.00000000000001")]
    [InlineData("0.9999999999999999999999999999999")]
    [InlineData("1e-29")]
    [InlineData("1e400")]
    [InlineData("9223372036854775808.0")]
    [InlineData("-9223372036854775809.0")]
    public void RejectNumbersThatAreNotExactIntegersInRange(string json)
    {
        Assert.Throws<JsonException>(() => JsonSerialization.Deserialize<HeroWidth>(json));
    }

    [Fact]
    public void CompareUncachedUnknownValuesByValue()
    {
        var stringValue = Color.Of("uncached-value");
        var sameStringValue = Color.Of("uncached-value");
        Assert.NotSame(stringValue, sameStringValue);
        Assert.Equal(stringValue, sameStringValue);
        Assert.Equal(stringValue.GetHashCode(), sameStringValue.GetHashCode());
        Assert.NotEqual(stringValue, Color.Of("UNCACHED-VALUE"));

        var numericValue = HeroWidth.Of(123456);
        var sameNumericValue = HeroWidth.Of(123456);
        Assert.NotSame(numericValue, sameNumericValue);
        Assert.Equal(numericValue, sameNumericValue);
        Assert.Equal(numericValue.GetHashCode(), sameNumericValue.GetHashCode());
        Assert.NotEqual(numericValue, HeroWidth.Of(123457));
    }

    [Fact]
    public void CompareEqualValuesWithEqualityOperators()
    {
        var first = JsonSerialization.Deserialize<Color>("\"uncached-value\"")!;
        var second = JsonSerialization.Deserialize<Color>("\"uncached-value\"")!;
        var known = JsonSerialization.Deserialize<Color>("\"red\"")!;
        Assert.NotSame(first, second);
        Assert.True(first == second);
        Assert.False(first != second);
        Assert.True(known == Color.Red);
        Assert.False(first == known);
        Assert.True(first != known);
        Assert.True(first == "uncached-value");
        Assert.True("uncached-value" == first);
        Assert.False(first != "uncached-value");
        Assert.False(first == "UNCACHED-VALUE");

        var width = JsonSerialization.Deserialize<HeroWidth>("123456")!;
        var sameWidth = JsonSerialization.Deserialize<HeroWidth>("123456")!;
        Assert.NotSame(width, sameWidth);
        Assert.True(width == sameWidth);
        Assert.False(width != sameWidth);
        Assert.True(width == 123456);
        Assert.True(123456 == width);
        Assert.False(width == HeroWidth.SevenHundredAndTwenty);
    }

    [Fact]
    public void CompareNullsWithEqualityOperators()
    {
        Color? none = null;
        Color? otherNone = null;
        string? noText = null;
        var value = Color.Of("uncached-value");
        Assert.True(none == otherNone);
        Assert.True(none == null);
        Assert.True(null == none);
        Assert.False(none != null);
        Assert.False(value == null);
        Assert.False(null == value);
        Assert.True(value != null);
        Assert.False(none == value);
        Assert.False(value == none);
        Assert.False(value == noText);
        Assert.True(none == noText);
        Assert.False(none == "red");

        Color? converted = noText;
        Assert.Null(converted);

        HeroWidth? noWidth = null;
        Assert.True(noWidth == null);
        Assert.False(HeroWidth.Of(123456) == null);
        Assert.False(noWidth == 720);
    }

    [Fact]
    public void KeepKnownInstancesWhenDeserializing()
    {
        Assert.Same(Color.Red, JsonSerialization.Deserialize<Color>("\"red\""));
        Assert.Same(HeroWidth.SevenHundredAndTwenty, JsonSerialization.Deserialize<HeroWidth>("720"));
    }

    [Fact]
    public void PreserveNullHandling()
    {
        Assert.Throws<ArgumentNullException>(() => Color.Of(null!));
        Assert.Null(JsonSerialization.Deserialize<Color>("null"));
        Assert.Equal("null", JsonSerialization.Serialize<Color?>(null));
    }
}
