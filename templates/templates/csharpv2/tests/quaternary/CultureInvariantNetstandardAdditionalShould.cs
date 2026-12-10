#nullable enable
using Company.Product.Feature.Subnamespace.Models.Shared;
using Company.Product.Feature.Subnamespace.Utils;
using NodaTime;
using System;
using System.Globalization;
using System.Text.Json;
using System.Text.Json.Serialization.Metadata;
using Xunit;

public class CultureInvariantNetstandardAdditionalShould
{
    private static T UnderCulture<T>(string name, Func<T> action)
    {
        var previous = CultureInfo.CurrentCulture;
        CultureInfo.CurrentCulture = new CultureInfo(name);
        try
        {
            return action();
        }
        finally
        {
            CultureInfo.CurrentCulture = previous;
        }
    }

    private static readonly JsonSerializerOptions Options = new JsonSerializerOptions { TypeInfoResolver = JsonTypeInfoResolver.Combine() };

    private static string JsonText(double value) =>
        JsonSerializer.Serialize(value, JsonMetadataServices.CreateValueInfo<double>(Options, JsonMetadataServices.DoubleConverter));

    private static string JsonText(float value) =>
        JsonSerializer.Serialize(value, JsonMetadataServices.CreateValueInfo<float>(Options, JsonMetadataServices.SingleConverter));

    [Theory]
    [InlineData(0x1BA7BE9B6FA28F3DL)]
    [InlineData(0x36B431081C257B4EL)]
    [InlineData(0x3FE5D54BF743FD1BL)]
    [InlineData(0x3FF199999999999AL)]
    [InlineData(unchecked((long)0x8000000000000000UL))]
    [InlineData(0x0000000000000001L)]
    [InlineData(unchecked((long)0x8000000000000001UL))]
    [InlineData(0x0010000000000000L)]
    [InlineData(0x7FEFFFFFFFFFFFFFL)]
    [InlineData(unchecked((long)0xFFEFFFFFFFFFFFFFUL))]
    public void SendDoubleTextAsTheJsonWriterDoes(long bits)
    {
        var value = BitConverter.Int64BitsToDouble(bits);

        var text = UnderCulture("de-DE", () => Utilities.ValueToString(value));

        Assert.Equal(JsonText(value), text);
        Assert.Equal(value, double.Parse(text, NumberStyles.Float, CultureInfo.InvariantCulture));
    }

    [Theory]
    [InlineData(0x3F8CCCCDL)]
    [InlineData(0x3DCCCCCDL)]
    [InlineData(0x4B800001L)]
    [InlineData(0x80000000L)]
    [InlineData(0x00000001L)]
    [InlineData(0x7F7FFFFFL)]
    [InlineData(0xFF7FFFFFL)]
    public void SendFloatTextAsTheJsonWriterDoes(long bits)
    {
        var value = BitConverterSingle((int)bits);

        var text = UnderCulture("de-DE", () => Utilities.ValueToString(value));

        Assert.Equal(JsonText(value), text);
        Assert.Equal(value, float.Parse(text, NumberStyles.Float, CultureInfo.InvariantCulture));
    }

    [Theory]
    [InlineData(double.NaN, "NaN")]
    [InlineData(double.PositiveInfinity, "Infinity")]
    [InlineData(double.NegativeInfinity, "-Infinity")]
    public void SendNonFiniteDoubleTextInvariantly(double value, string expected)
    {
        Assert.Equal(expected, UnderCulture("de-DE", () => Utilities.ValueToString(value)));
        Assert.Equal(expected, UnderCulture("de-DE", () => Utilities.ValueToString((float)value)));
    }

    private static float BitConverterSingle(int bits) =>
        BitConverter.ToSingle(BitConverter.GetBytes(bits), 0);

    [Theory]
    [InlineData("th-TH")]
    [InlineData("fa-IR")]
    [InlineData("ar-SA")]
    public void InitializeLocalDateConstantsAndDefaultsInTheGregorianCalendar(string culture)
    {
        var model = UnderCulture(culture, () => new DefaultsAndConsts() { NormalField = "normal" });

        Assert.Equal(new LocalDate(2020, 1, 1), model.ConstDate);
        Assert.Equal(new LocalDate(2020, 1, 1), model.DefaultDate);
    }
}
