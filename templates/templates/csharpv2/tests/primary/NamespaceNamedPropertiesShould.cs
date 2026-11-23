#nullable enable
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using System;
using System.Numerics;
using System.Text.Json;
using Xunit;

public class NamespaceNamedPropertiesShould
{
    [Fact]
    public void InitializeDefaultsNamedThroughShadowedNamespaces()
    {
        var value = new NamespaceNamedProperties();

        Assert.Equal(DefaultedEnum.Float, value.DefaultedEnum);
        Assert.Equal(DefaultedOpenEnum.High, value.DefaultedOpenEnum);
        Assert.Equal(new DateTime(2020, 1, 1, 0, 0, 0, DateTimeKind.Utc), value.DefaultedDateTime);
        Assert.Equal(DateTimeKind.Utc, value.DefaultedDateTime!.Value.Kind);
        Assert.Equal(new DateOnly(2020, 1, 2), value.DefaultedDate);
        Assert.Equal(new BigInteger(10), value.DefaultedBigInteger);
    }

    [Fact]
    public void RoundTripPropertiesNamedLikeNamespaces()
    {
        const string json = "{\"system\":\"urn:a\",\"openapi\":\"urn:b\",\"dateOnly\":\"c\",\"bigInteger\":\"d\"}";

        var value = JsonSerialization.Deserialize<NamespaceNamedProperties>(json)!;

        Assert.Equal("urn:a", value.System);
        Assert.Equal("urn:b", value.Openapi);
        Assert.Equal("c", value.DateOnly);
        Assert.Equal("d", value.BigInteger);

        using var written = JsonDocument.Parse(JsonSerialization.Serialize(value));
        Assert.Equal("urn:a", written.RootElement.GetProperty("system").GetString());
        Assert.Equal("urn:b", written.RootElement.GetProperty("openapi").GetString());
    }

    [Fact]
    public void OmitUnsetPropertiesNamedLikeNamespaces()
    {
        using var written = JsonDocument.Parse(JsonSerialization.Serialize(new NamespaceNamedProperties()));

        Assert.False(written.RootElement.TryGetProperty("system", out _));
        Assert.False(written.RootElement.TryGetProperty("openapi", out _));
        Assert.False(written.RootElement.TryGetProperty("dateOnly", out _));
        Assert.False(written.RootElement.TryGetProperty("bigInteger", out _));
    }
}
