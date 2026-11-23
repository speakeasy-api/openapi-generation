#nullable enable
using Openapi.Models;
using Openapi.Models.Operations;
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using System;
using System.Collections.Generic;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Text.Json.Nodes;
using System.Text.Json.Serialization;
using Xunit;
using Delta = Openapi.Models.Delta;
using Gamma = Openapi.Models.Gamma;

public class JsonContextShould
{
    private static void AssertJsonEqual(string expected, string actual) =>
        Assert.True(
            JsonNode.DeepEquals(JsonNode.Parse(expected), JsonNode.Parse(actual)),
            $"expected {expected}, got {actual}"
        );

    [Fact]
    public void DefineOneContextForModels()
    {
        var contexts = typeof(JsonSerialization)
            .Assembly.GetTypes()
            .Where(t => t.IsSubclassOf(typeof(JsonSerializerContext)))
            .Select(t => t.FullName)
            .OrderBy(name => name, StringComparer.Ordinal)
            .ToArray();

        Assert.Equal(
            new[]
            {
                "Openapi.Hooks.ClientCredentials.ClientCredentialsHookJsonContext",
                "Openapi.Utils.Json.ModelsJsonContext",
            },
            contexts
        );
    }

    [Fact]
    public void RejectTypesNotSerializedAsJson()
    {
        Assert.Throws<NotSupportedException>(() => JsonSerialization.Deserialize<RequiredWrappedFormBodyRequest>("{}"));
        Assert.Throws<NotSupportedException>(() => JsonSerialization.Deserialize<RequiredWrappedFormBodyResponse>("{}"));
        Assert.Throws<NotSupportedException>(() => JsonSerialization.Deserialize<HTTPMetadata>("{}"));
        Assert.Throws<NotSupportedException>(() => JsonSerialization.Deserialize<Security>("{}"));
    }

    [Theory]
    [InlineData("uri", "\"https://example.com/path\"")]
    [InlineData("version", "\"1.2\"")]
    [InlineData("statusCode", "200")]
    [InlineData("versionPolicy", "2")]
    [InlineData("method", "{\"Method\":\"GET\"}")]
    [InlineData("headerPair", "{\"Key\":\"k\",\"Value\":[\"v\"]}")]
    public void SerializeFrameworkValueHeldByObjectProperty(string kind, string expected)
    {
        object value = kind switch
        {
            "uri" => new Uri("https://example.com/path"),
            "version" => new Version(1, 2),
            "statusCode" => HttpStatusCode.OK,
            "versionPolicy" => HttpVersionPolicy.RequestVersionExact,
            "method" => HttpMethod.Get,
            _ => new KeyValuePair<string, IEnumerable<string>>("k", new[] { "v" }),
        };
        var model = new SmartUnionAnyFieldB { B = value };

        var json = JsonSerialization.Serialize(model);

        AssertJsonEqual($"{{\"b\":{expected}}}", json);
        AssertJsonEqual(json, JsonSerialization.Serialize(JsonSerialization.Deserialize<SmartUnionAnyFieldB>(json)!));
    }

    [Fact]
    public void RoundTripSameNamedModelsOfIsolatedNamespaces()
    {
        const string json =
            "{\"items\":[{\"id\":\"a\"}],\"itemsByKey\":{\"k\":{\"id\":\"b\"}},"
            + "\"statuses\":[\"enabled\",null],\"maybeItem\":null}";

        var gamma = new Gamma.IsolatedHolder
        {
            Items = new List<Gamma.IsolatedItem> { new Gamma.IsolatedItem { Id = "a" } },
            ItemsByKey = new Dictionary<string, Gamma.IsolatedItem> { ["k"] = new Gamma.IsolatedItem { Id = "b" } },
            Statuses = new List<Gamma.IsolatedStatus?> { Gamma.IsolatedStatus.Enabled, null },
            MaybeItem = OptionalNullable<Gamma.IsolatedItem?>.Set(null),
        };
        var delta = new Delta.IsolatedHolder
        {
            Items = new List<Delta.IsolatedItem> { new Delta.IsolatedItem { Id = "a" } },
            ItemsByKey = new Dictionary<string, Delta.IsolatedItem> { ["k"] = new Delta.IsolatedItem { Id = "b" } },
            Statuses = new List<Delta.IsolatedStatus?> { Delta.IsolatedStatus.Enabled, null },
            MaybeItem = OptionalNullable<Delta.IsolatedItem?>.Set(null),
        };

        AssertJsonEqual(json, JsonSerialization.Serialize(gamma));
        AssertJsonEqual(json, JsonSerialization.Serialize(delta));

        var gammaRead = JsonSerialization.Deserialize<Gamma.IsolatedHolder>(json);
        var deltaRead = JsonSerialization.Deserialize<Delta.IsolatedHolder>(json);
        Assert.Equal("b", gammaRead!.ItemsByKey!["k"].Id);
        Assert.Equal(Delta.IsolatedStatus.Enabled, deltaRead!.Statuses![0]);
        AssertJsonEqual(json, JsonSerialization.Serialize(gammaRead));
        AssertJsonEqual(json, JsonSerialization.Serialize(deltaRead));
    }
}
