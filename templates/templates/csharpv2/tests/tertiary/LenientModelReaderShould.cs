#nullable enable
using System;
using System.Text.Json;
using System.Text.Json.Serialization;
using No_Security.API.Utils.Json;
using Xunit;

public class LenientModelReaderShould
{
    public static TheoryData<Exception, bool> Exceptions => new TheoryData<Exception, bool>
    {
        { new JsonException(), true },
        { new FormatException(), true },
        { new OverflowException(), true },
        { new InvalidOperationException(), true },
        { new NotSupportedException(), false },
        { new ArgumentException(), false },
        { new NullReferenceException(), false },
    };

    [Theory]
    [MemberData(nameof(Exceptions))]
    public void ClassifyMalformedValueExceptions(Exception exception, bool expected)
    {
        Assert.Equal(expected, LenientModelReader.IsMalformedValue(exception));
    }

    [Theory]
    [InlineData("json")]
    [InlineData("format")]
    [InlineData("overflow")]
    [InlineData("invalid-operation")]
    public void SkipMemberWhoseConverterRejectsTheValue(string failure)
    {
        var constructed = LenientModelReader.TryConstructUnvalidated(
            "{\"name\":\"widget\",\"probe\":\"" + failure + "\",\"count\":3}",
            LenientModelReaderContext.Default.LenientProbe,
            out var value
        );

        Assert.True(constructed);
        Assert.Equal("widget", value.Name);
        Assert.Null(value.Probe);
        Assert.Equal(3, value.Count);
    }

    [Fact]
    public void PropagateNotSupportedExceptionFromConverter()
    {
        Assert.Throws<NotSupportedException>(() =>
            LenientModelReader.TryConstructUnvalidated(
                "{\"name\":\"widget\",\"probe\":\"not-supported\"}",
                LenientModelReaderContext.Default.LenientProbe,
                out _
            )
        );
    }

    [Fact]
    public void PropagateNotSupportedExceptionRaisedWhileSalvagingAMember()
    {
        SequencedStringConverter.Calls = 0;
        SequencedStringConverter.Plan = call => call == 1 ? new JsonException() : new NotSupportedException();

        Assert.Throws<NotSupportedException>(() =>
            LenientModelReader.TryConstructUnvalidated(
                "{\"name\":\"widget\",\"probe\":\"x\"}",
                LenientModelReaderContext.Default.SequencedLenientProbe,
                out _
            )
        );
    }

    [Fact]
    public void PropagateNotSupportedExceptionRaisedByTheFirstRead()
    {
        SequencedStringConverter.Calls = 0;
        SequencedStringConverter.Plan = call => call == 1 ? new NotSupportedException() : null;

        Assert.Throws<NotSupportedException>(() =>
            LenientModelReader.TryConstructUnvalidated(
                "{\"name\":\"widget\",\"probe\":\"x\"}",
                LenientModelReaderContext.Default.SequencedLenientProbe,
                out _
            )
        );
    }
}

public sealed class LenientProbe
{
    [JsonPropertyName("name")]
    public string? Name { get; set; }

    [JsonPropertyName("probe")]
    [JsonConverter(typeof(ThrowingStringConverter))]
    public string? Probe { get; set; }

    [JsonPropertyName("count")]
    public int Count { get; set; }
}

public sealed class ThrowingStringConverter : JsonConverter<string>
{
    public override string Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
    {
        throw reader.GetString() switch
        {
            "json" => new JsonException(),
            "format" => new FormatException(),
            "overflow" => new OverflowException(),
            "invalid-operation" => new InvalidOperationException(),
            _ => new NotSupportedException(),
        };
    }

    public override void Write(Utf8JsonWriter writer, string value, JsonSerializerOptions options) =>
        writer.WriteStringValue(value);
}

public sealed class SequencedLenientProbe
{
    [JsonPropertyName("name")]
    public string? Name { get; set; }

    [JsonPropertyName("probe")]
    [JsonConverter(typeof(SequencedStringConverter))]
    public string? Probe { get; set; }
}

public sealed class SequencedStringConverter : JsonConverter<string>
{
    public static int Calls;
    public static Func<int, Exception?> Plan = _ => null;

    public override string? Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
    {
        var failure = Plan(++Calls);
        return failure == null ? reader.GetString() : throw failure;
    }

    public override void Write(Utf8JsonWriter writer, string value, JsonSerializerOptions options) =>
        writer.WriteStringValue(value);
}

[JsonSerializable(typeof(LenientProbe))]
[JsonSerializable(typeof(SequencedLenientProbe))]
internal partial class LenientModelReaderContext : JsonSerializerContext
{
}
