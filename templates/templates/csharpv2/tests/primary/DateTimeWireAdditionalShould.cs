#nullable enable
using Openapi;
using Openapi.Models.Operations;
using Openapi.Models.Shared;
using Openapi.Utils;
using Openapi.Utils.Json;
using System;
using System.Globalization;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Text;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
using Xunit;

public class DateTimeWireAdditionalShould
{
    private static readonly DateTime Unspecified = new DateTime(2024, 1, 2, 3, 4, 5, DateTimeKind.Unspecified);

    [Fact]
    public void WriteUnspecifiedKindAsUtcWithoutShift()
    {
        Assert.Equal("\"2024-01-02T03:04:05.0000000Z\"", Write(Unspecified));
        Assert.Equal("2024-01-02T03:04:05.0000000Z", Utilities.ValueToString(Unspecified));
    }

    [Fact]
    public void WriteUtcKindUnchanged()
    {
        var utc = new DateTime(2024, 1, 2, 3, 4, 5, DateTimeKind.Utc);

        Assert.Equal("\"2024-01-02T03:04:05.0000000Z\"", Write(utc));
        Assert.Equal("2024-01-02T03:04:05.0000000Z", Utilities.ValueToString(utc));
    }

    [Fact]
    public void ConvertLocalKindToUtc()
    {
        var local = new DateTime(2024, 1, 2, 3, 4, 5, DateTimeKind.Local);
        var expected = local.ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ss.fffffffZ", CultureInfo.InvariantCulture);

        Assert.Equal("\"" + expected + "\"", Write(local));
        Assert.Equal(expected, Utilities.ValueToString(local));
    }

    [Theory]
    [InlineData("2024-01-02T03:04:05Z", DateTimeKind.Utc, "2024-01-02T03:04:05.0000000Z")]
    [InlineData("2024-01-02T03:04:05.1234567Z", DateTimeKind.Utc, "2024-01-02T03:04:05.1234567Z")]
    [InlineData("2024-01-02T03:04:05+02:00", DateTimeKind.Local, "2024-01-02T01:04:05.0000000Z")]
    [InlineData("2024-01-02t03:04:05z", DateTimeKind.Utc, "2024-01-02T03:04:05.0000000Z")]
    [InlineData("2024-01-02t03:04:05+02:00", DateTimeKind.Local, "2024-01-02T01:04:05.0000000Z")]
    [InlineData("2024-01-02\\u007403:04:05\\u007a", DateTimeKind.Utc, "2024-01-02T03:04:05.0000000Z")]
    [InlineData("2024-01-02T03:04:05", DateTimeKind.Unspecified, "2024-01-02T03:04:05.0000000Z")]
    [InlineData("2024-01-02", DateTimeKind.Unspecified, "2024-01-02T00:00:00.0000000Z")]
    public void ReadIso8601Text(string text, DateTimeKind kind, string written)
    {
        var value = Read("\"" + text + "\"");

        Assert.Equal(kind, value.Kind);
        Assert.Equal("\"" + written + "\"", Write(value));
    }

    [Theory]
    [InlineData("1/2/2024")]
    [InlineData("Jan 2 2024")]
    [InlineData("2024-01-02 03:04:05Z")]
    [InlineData("20240102T030405Z")]
    [InlineData("")]
    public void RejectNonIso8601Text(string text)
    {
        var ex = Assert.Throws<JsonException>(() => Read("\"" + text + "\""));
        Assert.Contains(text, ex.Message);
    }

    [Fact]
    public async Task SendUnspecifiedKindBodyAsUtcWithoutShift()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.RequestBodies.RequestBodyPostJsonDataTypesDateTimeAsync(Unspecified);

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal("\"2024-01-02T03:04:05.0000000Z\"", res.Object!.Data);
    }

    [Fact]
    public async Task SendUnspecifiedKindQueryParameterAsUtcWithoutShift()
    {
        var sdk = new SDK(client: new NoContentHttpClient());

        var res = await sdk.Generation.DateTimeParamWithDefaultAsync(Unspecified);

        Assert.Equal(HttpStatusCode.NoContent, res.HttpMeta.Response.StatusCode);
        Assert.EndsWith(
            "/anything/dateTimeParamWithDefault?dateTimeInput=2024-01-02T03%3A04%3A05.0000000Z",
            res.HttpMeta.Request.RequestUri!.OriginalString
        );
    }

    [Fact]
    public void InitializeOffsetFreeDefaultAndConstAsUtcWithoutShift()
    {
        var expected = new DateTime(2024, 1, 2, 3, 4, 5, DateTimeKind.Utc);
        var model = new OffsetFreeDateTimeDefaults();
        var request = new OffsetFreeDateTimeDefaultsPostRequest();

        Assert.Equal(expected, model.DefaultDateTime);
        Assert.Equal(DateTimeKind.Utc, model.DefaultDateTime!.Value.Kind);
        Assert.Equal(expected, model.ConstDateTime);
        Assert.Equal(DateTimeKind.Utc, model.ConstDateTime.Kind);
        Assert.Equal(expected, request.At);
        Assert.Equal(DateTimeKind.Utc, request.At!.Value.Kind);
    }

    [Fact]
    public async Task SendOffsetFreeDefaultsAndConstWithoutShift()
    {
        var sdk = new SDK(client: new NoContentHttpClient());

        var res = await sdk.Generation.OffsetFreeDateTimeDefaultsPostAsync(new OffsetFreeDateTimeDefaults());

        Assert.Equal(HttpStatusCode.NoContent, res.HttpMeta.Response.StatusCode);
        Assert.EndsWith(
            "/anything/offsetFreeDateTimeDefaults?at=2024-01-02T03%3A04%3A05.0000000Z",
            res.HttpMeta.Request.RequestUri!.OriginalString
        );
        var body = await res.HttpMeta.Request.Content!.ReadAsStringAsync();
        Assert.Contains("\"defaultDateTime\":\"2024-01-02T03:04:05.0000000Z\"", body);
        Assert.Contains("\"constDateTime\":\"2024-01-02T03:04:05\"", body);
    }

    [Fact]
    public void KeepTheInstantOfZonedDefaultsAndConsts()
    {
        var expected = new DateTime(2020, 1, 1, 0, 0, 0, DateTimeKind.Utc);
        var model = new DefaultsAndConsts();

        Assert.Equal(expected, model.DefaultDateTime);
        Assert.Equal(DateTimeKind.Utc, model.DefaultDateTime!.Value.Kind);
        Assert.Equal(expected, model.ConstDateTime);
        Assert.Equal(DateTimeKind.Utc, model.ConstDateTime.Kind);
        Assert.Equal(
            new DateTime(2023, 10, 13, 12, 42, 42, 999, DateTimeKind.Utc),
            new DateTimeParamWithDefaultRequest().DateTimeInput
        );
    }

    private static string Write(DateTime value)
    {
        using var stream = new MemoryStream();
        using (var writer = new Utf8JsonWriter(stream))
        {
            new DateTimeJsonConverter().Write(writer, value, JsonOptions.SerializerOptions);
        }
        return Encoding.UTF8.GetString(stream.ToArray());
    }

    private static DateTime Read(string json)
    {
        var reader = new Utf8JsonReader(Encoding.UTF8.GetBytes(json));
        reader.Read();
        return new DateTimeJsonConverter().Read(ref reader, typeof(DateTime), JsonOptions.SerializerOptions);
    }

    private sealed class NoContentHttpClient : IDefaultHttpClient
    {
        public Task<HttpResponseMessage> SendAsync(
            HttpRequestMessage request,
            CancellationToken cancellationToken = default
        ) => Task.FromResult(new HttpResponseMessage(HttpStatusCode.NoContent) { RequestMessage = request });

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request) => Task.FromResult(request);
    }
}
