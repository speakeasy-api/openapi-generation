#nullable enable
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Reflection;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading;
using System.Threading.Tasks;
using Openapi.Utils;
using Xunit;

// Compat — v2 implementation of the test-side glue defined in
// templates/csharp/tests/primary/Compat.cs. Same public signatures, v2-native
// implementations using System.Text.Json with the source-generated
// JsonTypeInfoResolver chain wired up via JsonOptions.
public static class Compat
{
    public static T DeserializeJson<T>(string json) =>
        JsonSerializer.Deserialize<T>(json, Openapi.Utils.Json.JsonOptions.SerializerOptions)!;

    public static string SerializeJson(object? value) =>
        JsonSerializer.Serialize(value, Openapi.Utils.Json.JsonOptions.SerializerOptions);

    public static void AssertIsJsonParseException(Exception? ex) =>
        Assert.IsType<JsonException>(ex);

    // Variant-specific parser error message for the malformed body "{,}" used in the
    // errors test handler. System.Text.Json emits a different message than Newtonsoft.
    public const string MalformedJsonInnerMessage =
        "',' is an invalid start of a property name. Expected a '\"'. Path: $ | LineNumber: 0 | BytePositionInLine: 1.";

    // Test-only shim for the v1 RequestBodySerializer.Serialize signature.
    // Tests under csharp/tests/primary call this through Compat to keep a single
    // call site across v1 and v2. The v2 production API splits per
    // serialization-method into typed entry points; Compat rebuilds the
    // v1-shaped `(object body, string method, ...)` dispatch on top of those
    // typed methods. Reflection-mode JSON path is AOT-hostile but tests are
    // not AOT-published, so we silence the analyzer here.
    [RequiresUnreferencedCode("Test-only path; production callers use SerializeJsonBody<T>.")]
    [RequiresDynamicCode("Test-only path; production callers use SerializeJsonBody<T>.")]
    public static HttpContent? SerializeRequestBody(
        object? body,
        string requestField,
        string method,
        bool nullable,
        bool optional,
        string format = ""
    )
    {
        if (body == null)
        {
            if (!nullable && !optional)
            {
                throw new ArgumentNullException(nameof(body), "request body is required");
            }
            if (nullable && method == "json")
            {
                return RequestBodySerializer.NullJsonBody();
            }
            return null;
        }

        return method switch
        {
            "json" => RequestBodySerializer.SerializeJsonBodyUntyped(body, format),
            "raw" => RequestBodySerializer.SerializeRaw(body),
            "string" => RequestBodySerializer.SerializeString(body),
            _ => throw new NotSupportedException(
                $"Serialization method '{method}' is not supported by Compat.SerializeRequestBody."
            ),
        };
    }

    [RequiresUnreferencedCode("Reflects over user types to stringify class/list/map shapes for tests.")]
    [RequiresDynamicCode("Reflects over user types to stringify class/list/map shapes for tests.")]
    public static string ToString(object? value)
    {
        if (value == null) return "";
        if (value is string s) return s;
        var t = value.GetType();
        if (t.IsPrimitive || t.IsEnum || Utilities.IsDate(value)
            || value is System.Numerics.BigInteger || t == typeof(decimal))
        {
            return Utilities.ValueToString(value);
        }
        return JsonSerializer.Serialize(value, t, Openapi.Utils.Json.JsonOptions.SerializerOptions);
    }

    public const string UnknownNoRawPayloadMessage =
        "Unknown union value has no raw payload; construct via CreateUnknown(JsonElement).";

    public static JsonElement ParseRaw(string json)
    {
        using var doc = JsonDocument.Parse(json);
        return doc.RootElement.Clone();
    }

    public static bool RawEquals(JsonElement? raw, string json) =>
        raw is { } r && JsonNode.DeepEquals(JsonNode.Parse(r.GetRawText()), JsonNode.Parse(json));

    public static string? RawString(JsonElement? raw, string property) =>
        raw is { ValueKind: JsonValueKind.Object } r && r.TryGetProperty(property, out var p) && p.ValueKind == JsonValueKind.String
            ? p.GetString()
            : null;

    public static int? RawInt(JsonElement? raw, string property) =>
        raw is { ValueKind: JsonValueKind.Object } r && r.TryGetProperty(property, out var p) && p.ValueKind == JsonValueKind.Number
            ? p.GetInt32()
            : null;

    public static bool RawIsString(JsonElement? raw, string property) =>
        raw is { ValueKind: JsonValueKind.Object } r && r.TryGetProperty(property, out var p) && p.ValueKind == JsonValueKind.String;

    public static void AssertSameRaw(JsonElement expected, JsonElement? actual) =>
        Assert.True(actual is { } a && JsonNode.DeepEquals(JsonNode.Parse(expected.GetRawText()), JsonNode.Parse(a.GetRawText())));

    public static Exception AssertThrowsAnyJsonException(Action action) =>
        Assert.ThrowsAny<JsonException>(action);

    public static T? DeserializeWithDefaultSettings<T>(string json) =>
        JsonSerializer.Deserialize<T>(json, Openapi.Utils.Json.JsonOptions.SerializerOptions);

    public static string SerializeWithDefaultSettings(object? value) => SerializeJson(value);

    // Root types missing from the source-generated contexts (e.g. List<Model> only built by tests).
    [RequiresUnreferencedCode("Test-only reflection fallback for unregistered root types.")]
    [RequiresDynamicCode("Test-only reflection fallback for unregistered root types.")]
    public static T? DeserializeUnregistered<T>(string json)
    {
        var sdkOptions = Openapi.Utils.Json.JsonOptions.SerializerOptions;
        var options = new JsonSerializerOptions(sdkOptions)
        {
            TypeInfoResolver = System.Text.Json.Serialization.Metadata.JsonTypeInfoResolver.Combine(
                sdkOptions.TypeInfoResolver,
                new System.Text.Json.Serialization.Metadata.DefaultJsonTypeInfoResolver()
            ),
        };
        return JsonSerializer.Deserialize<T>(json, options);
    }

    public static Exception AssertThrowsJsonSerializationException(Action action) =>
        Assert.ThrowsAny<JsonException>(action);

    public static readonly Type OptionalNullableType = typeof(global::Openapi.Models.OptionalNullable<>);

    public static EventStreamReader<T>? Events<T>(IAsyncEnumerable<T>? stream) =>
        stream == null ? null : new EventStreamReader<T>(stream);

    // Exposes the v1 EventStream<T> pull API (Next/Dispose/IsClosed) over a v2 IAsyncEnumerable<T>.
    public sealed class EventStreamReader<T> : IDisposable
    {
        private readonly IAsyncEnumerable<T> _source;
        private IAsyncEnumerator<T>? _enumerator;

        public EventStreamReader(IAsyncEnumerable<T> source) => _source = source;

        public bool IsClosed { get; private set; }

        public async Task<T?> Next(CancellationToken? cancellationToken = null)
        {
            if (IsClosed)
            {
                return default;
            }
            _enumerator ??= _source.GetAsyncEnumerator(cancellationToken ?? CancellationToken.None);
            try
            {
                if (await _enumerator.MoveNextAsync())
                {
                    return _enumerator.Current;
                }
            }
            catch
            {
                Dispose();
                throw;
            }
            Dispose();
            return default;
        }

        public void Dispose()
        {
            if (IsClosed)
            {
                return;
            }
            IsClosed = true;
            _enumerator?.DisposeAsync().AsTask().GetAwaiter().GetResult();
        }
    }

}
