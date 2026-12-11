#nullable enable
using Openapi;
using Openapi.Models.Shared;
using Openapi.Utils;
using Openapi.Utils.Json;
using Openapi.Utils.Sse;
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Numerics;
using System.Reflection;
using System.Text;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
using Xunit;

public class CultureInvariantWireAdditionalShould
{
    private sealed record Recorded(
        Uri Uri,
        Dictionary<string, string> Headers,
        string? Body,
        Dictionary<string, string> Parts
    );

    private sealed class RecordingHttpClient : IDefaultHttpClient
    {
        private readonly string? _jsonResponse;

        public RecordingHttpClient(string? jsonResponse = null)
        {
            _jsonResponse = jsonResponse;
        }

        public List<Recorded> Requests { get; } = new();

        public Recorded? Request => Requests.LastOrDefault();

        public async Task<HttpResponseMessage> SendAsync(
            HttpRequestMessage request,
            CancellationToken cancellationToken = default
        )
        {
            var parts = new Dictionary<string, string>();
            string? body = null;
            if (request.Content is MultipartFormDataContent multipart)
            {
                foreach (var part in multipart)
                {
                    parts[part.Headers.ContentDisposition!.Name!.Trim('"')] =
                        await part.ReadAsStringAsync();
                }
            }
            else if (request.Content != null)
            {
                body = await request.Content.ReadAsStringAsync();
            }

            Requests.Add(
                new Recorded(
                    request.RequestUri!,
                    request.Headers.ToDictionary(h => h.Key, h => string.Join(",", h.Value)),
                    body,
                    parts
                )
            );
            var response = new HttpResponseMessage(HttpStatusCode.OK) { RequestMessage = request };
            if (_jsonResponse != null)
            {
                response.Content = new StringContent(_jsonResponse, Encoding.UTF8, "application/json");
            }
            return response;
        }

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request) =>
            Task.FromResult(request);
    }

    private static CultureInfo Culture(string name) => new CultureInfo(name);

    private static async Task UnderCulture(CultureInfo culture, Func<Task> action)
    {
        var previous = CultureInfo.CurrentCulture;
        CultureInfo.CurrentCulture = culture;
        try
        {
            await action();
        }
        finally
        {
            CultureInfo.CurrentCulture = previous;
        }
    }

    private static T UnderCulture<T>(CultureInfo culture, Func<T> action)
    {
        var previous = CultureInfo.CurrentCulture;
        CultureInfo.CurrentCulture = culture;
        try
        {
            return action();
        }
        finally
        {
            CultureInfo.CurrentCulture = previous;
        }
    }

    private static async Task<Recorded> SendUnder(
        string culture,
        Func<SDK, Task> call,
        string? serverUrl = null
    )
    {
        var client = new RecordingHttpClient();
        var sdk = new SDK(serverUrl: serverUrl, client: client);
        await UnderCulture(
            Culture(culture),
            async () =>
            {
                try
                {
                    await call(sdk);
                }
                catch (Exception) when (client.Request != null) { }
            }
        );
        return Assert.IsType<Recorded>(client.Request);
    }

    private static SimpleObject SimpleObjectWithFractions()
    {
        var obj = Helpers.CreateSimpleObject();
        obj.Num = 1.5D;
        obj.Float32 = 1.5F;
        return obj;
    }

    private static Dictionary<string, string> ParseForm(string? body) =>
        (body ?? "")
            .Split('&')
            .Select(pair => pair.Split('='))
            .ToDictionary(kv => WebUtility.UrlDecode(kv[0]), kv => WebUtility.UrlDecode(kv[1]));

    [Fact]
    public async Task SendFractionalPathParamWithInvariantDecimalPoint()
    {
        var sent = await SendUnder(
            "de-DE",
            sdk => sdk.Parameters.SimplePathParameterPrimitivesAsync("test", true, 1, 1.5D)
        );

        Assert.EndsWith("/num/1.5", sent.Uri.AbsolutePath);
    }

    [Fact]
    public async Task SendFractionalQueryParamWithInvariantDecimalPoint()
    {
        var sent = await SendUnder(
            "de-DE",
            sdk => sdk.Parameters.FormQueryParamsPrimitiveAsync("test", true, 1, 1.5D)
        );

        Assert.Contains("numParam=1.5", sent.Uri.Query);
    }

    [Fact]
    public async Task SendFractionalHeaderWithInvariantDecimalPoint()
    {
        var sent = await SendUnder(
            "de-DE",
            sdk => sdk.Parameters.HeaderParamsPrimitiveAsync("test", true, 1, 1.5D)
        );

        Assert.Equal("1.5", sent.Headers["X-Header-Number"]);
    }

    [Fact]
    public async Task SendFractionalFormFieldsWithInvariantDecimalPoint()
    {
        var sent = await SendUnder(
            "de-DE",
            sdk => sdk.RequestBodies.RequestBodyPostFormSimpleAsync(SimpleObjectWithFractions())
        );

        var fields = ParseForm(sent.Body);
        Assert.Equal("1.5", fields["num"]);
        Assert.Equal("1.5", fields["float32"]);
    }

    [Fact]
    public async Task SendFractionalMultipartPartsWithInvariantDecimalPoint()
    {
        var sent = await SendUnder(
            "de-DE",
            sdk => sdk.RequestBodies.RequestBodyPutMultipartSimpleAsync(SimpleObjectWithFractions())
        );

        Assert.Equal("1.5", sent.Parts["num"]);
        Assert.Equal("1.5", sent.Parts["float32"]);
    }

    [Fact]
    public async Task SendNegativeIntegerQueryParamWithAsciiMinus()
    {
        var sent = await SendUnder(
            "sv-SE",
            sdk => sdk.Parameters.FormQueryParamsPrimitiveAsync("test", true, -5, 1D)
        );

        Assert.Contains("intParam=-5", sent.Uri.Query);
    }

    [Fact]
    public async Task SendNegativeIntegerHeaderWithAsciiMinus()
    {
        var sent = await SendUnder(
            "sv-SE",
            sdk => sdk.Parameters.HeaderParamsPrimitiveAsync("test", true, -5, 1D)
        );

        Assert.Equal("-5", sent.Headers["X-Header-Integer"]);
    }

    [Theory]
    [InlineData(0.6822871999174D)]
    [InlineData(0.1D)]
    [InlineData(1.7976931348623157E+308D)]
    public void SendDoubleTextThatParsesBackToTheSameValue(double value)
    {
        var text = UnderCulture(Culture("de-DE"), () => Utilities.ValueToString(value));

        Assert.Equal(value, double.Parse(text, NumberStyles.Float, CultureInfo.InvariantCulture));
        Assert.Equal(value.ToString("R", CultureInfo.InvariantCulture), text);
    }

    [Theory]
    [InlineData(0.1F)]
    [InlineData(16777215F)]
    [InlineData(3.4028235E+38F)]
    public void SendFloatTextThatParsesBackToTheSameValue(float value)
    {
        var text = UnderCulture(Culture("de-DE"), () => Utilities.ValueToString(value));

        Assert.Equal(value, float.Parse(text, NumberStyles.Float, CultureInfo.InvariantCulture));
        Assert.Equal(value.ToString("R", CultureInfo.InvariantCulture), text);
    }

    private static readonly JsonSerializerOptions JsonTextOptions = new JsonSerializerOptions
    {
        TypeInfoResolver = System.Text.Json.Serialization.Metadata.JsonTypeInfoResolver.Combine(),
    };

    [Theory]
    [InlineData(0x1BA7BE9B6FA28F3DL)]
    [InlineData(0x36B431081C257B4EL)]
    [InlineData(0x3FE5D54BF743FD1BL)]
    [InlineData(unchecked((long)0x8000000000000000UL))]
    [InlineData(0x0000000000000001L)]
    [InlineData(0x0010000000000000L)]
    [InlineData(0x7FEFFFFFFFFFFFFFL)]
    public void SendDoubleTextAsTheJsonWriterDoes(long bits)
    {
        var value = BitConverter.Int64BitsToDouble(bits);
        var json = JsonSerializer.Serialize(
            value,
            System.Text.Json.Serialization.Metadata.JsonMetadataServices.CreateValueInfo<double>(
                JsonTextOptions,
                System.Text.Json.Serialization.Metadata.JsonMetadataServices.DoubleConverter
            )
        );

        Assert.Equal(json, UnderCulture(Culture("de-DE"), () => Utilities.ValueToString(value)));
    }

    [Theory]
    [InlineData(0x3F8CCCCD)]
    [InlineData(0x4B800001)]
    [InlineData(unchecked((int)0x80000000))]
    [InlineData(0x00000001)]
    [InlineData(0x7F7FFFFF)]
    public void SendFloatTextAsTheJsonWriterDoes(int bits)
    {
        var value = BitConverter.ToSingle(BitConverter.GetBytes(bits), 0);
        var json = JsonSerializer.Serialize(
            value,
            System.Text.Json.Serialization.Metadata.JsonMetadataServices.CreateValueInfo<float>(
                JsonTextOptions,
                System.Text.Json.Serialization.Metadata.JsonMetadataServices.SingleConverter
            )
        );

        Assert.Equal(json, UnderCulture(Culture("de-DE"), () => Utilities.ValueToString(value)));
    }

    [Fact]
    public void FormatNegativeNumericOpenEnumWithAsciiMinus()
    {
        Assert.Equal("-5", UnderCulture(Culture("sv-SE"), () => HeroWidth.Of(-5).ToString()));
    }

    [Fact]
    public void KeepIgnorableCharacterBeforeLeadingSpaceOfSseFieldValue()
    {
        var parser = new SseStreamParser();

        parser.Parse("data:\u00AD x");
        var sseEvent = parser.Parse("");

        Assert.NotNull(sseEvent);
        Assert.Equal("\u00AD x", sseEvent!.Data);
    }

    [Fact]
    public void ReadSseRetryDigitsIndependentlyOfTheCurrentPositiveSign()
    {
        var culture = (CultureInfo)CultureInfo.InvariantCulture.Clone();
        culture.NumberFormat.PositiveSign = "1";

        var sseEvent = UnderCulture(
            culture,
            () =>
            {
                var parser = new SseStreamParser();
                parser.Parse("retry:15");
                parser.Parse("data:x");
                return parser.Parse("");
            }
        );

        Assert.NotNull(sseEvent);
        Assert.Equal(15, sseEvent!.Retry);
    }

    [Theory]
    [InlineData("fa-IR")]
    [InlineData("ar-SA")]
    public async Task FollowTheLastItemCursorOfAPage(string culture)
    {
        var client = new RecordingHttpClient("{\"numPages\":1,\"resultArray\":[10,20]}");
        var sdk = new SDK(client: client);

        await UnderCulture(
            Culture(culture),
            async () =>
            {
                var page = await sdk.Pagination.PaginationCursorParamsAsync(cursor: 1);
                await page.Next!();
            }
        );

        Assert.Equal(2, client.Requests.Count);
        Assert.Contains("cursor=20", client.Requests[1].Uri.Query);
    }

    [Theory]
    [InlineData("fa-IR")]
    [InlineData("ar-SA")]
    public void ResolveANegativeArrayIndex(string culture)
    {
        using var doc = JsonDocument.Parse("{\"items\":[10,20]}");

        var found = UnderCulture(
            Culture(culture),
            () => JsonPath.TryResolve(doc.RootElement, "$.items[-1]", out var item) ? item.GetInt32() : (int?)null
        );

        Assert.Equal(20, found);
    }

    [Theory]
    [InlineData("th-TH")]
    [InlineData("ar-SA")]
    [InlineData("fa-IR")]
    public void HonourAFutureHttpDateRetryAfter(string culture)
    {
        var retryAfterMs = typeof(Openapi.Utils.Retries.Retries).GetMethod(
            "RetryAfterMs",
            BindingFlags.NonPublic | BindingFlags.Static
        )!;
        var response = new HttpResponseMessage(HttpStatusCode.TooManyRequests);
        response.Headers.TryAddWithoutValidation(
            "Retry-After",
            DateTimeOffset.UtcNow.AddHours(1).ToString("r", CultureInfo.InvariantCulture)
        );

        var delayMs = UnderCulture(
            Culture(culture),
            () => (long)retryAfterMs.Invoke(null, new object[] { response })!
        );

        Assert.InRange(delayMs, 3_500_000L, 3_600_000L);
    }

    [Theory]
    [InlineData("Retry-After", 15_000L)]
    [InlineData("retry-after-ms", 15L)]
    public void ReadNumericRetryHeadersIndependentlyOfTheCurrentPositiveSign(string header, long expectedMs)
    {
        var retryAfterMs = typeof(Openapi.Utils.Retries.Retries).GetMethod(
            "RetryAfterMs",
            BindingFlags.NonPublic | BindingFlags.Static
        )!;
        var response = new HttpResponseMessage(HttpStatusCode.TooManyRequests);
        response.Headers.TryAddWithoutValidation(header, "15");
        var culture = (CultureInfo)CultureInfo.InvariantCulture.Clone();
        culture.NumberFormat.PositiveSign = "1";

        var delayMs = UnderCulture(culture, () => (long)retryAfterMs.Invoke(null, new object[] { response })!);

        Assert.Equal(expectedMs, delayMs);
    }

    [Theory]
    [InlineData("th-TH")]
    [InlineData("fa-IR")]
    [InlineData("ar-SA")]
    public void InitializeDateConstantsAndDefaultsInTheGregorianCalendar(string culture)
    {
        var model = UnderCulture(
            Culture(culture),
            () => new DefaultsAndConsts() { NormalField = "normal" }
        );

        Assert.Equal(new DateOnly(2020, 1, 1), model.ConstDate);
        Assert.Equal(new DateOnly(2020, 1, 1), model.DefaultDate);
    }

    [Theory]
    [InlineData("fa-IR")]
    [InlineData("ar-SA")]
    public void InitializeNegativeBigIntegerConstantsAndDefaults(string culture)
    {
        var model = UnderCulture(Culture(culture), () => new NegativeBigIntegerInitializers());

        Assert.Equal(new BigInteger(-9007199254740991L), model.ConstBigInt);
        Assert.Equal(BigInteger.Parse("-123456789012345678901", CultureInfo.InvariantCulture), model.ConstBigIntStr);
        Assert.Equal(new BigInteger(-9007199254740991L), model.DefaultBigInt);
        Assert.Equal(BigInteger.Parse("-123456789012345678901", CultureInfo.InvariantCulture), model.DefaultBigIntStr);
    }

    [Fact]
    public void WriteNumericFreeFormDictionaryKeysInvariantly()
    {
        var obj = Helpers.CreateSimpleObject();
        obj.Any = new Dictionary<double, object> { [1.5] = "x" };
        var negative = Helpers.CreateSimpleObject();
        negative.Any = new Dictionary<long, object> { [-5] = "y" };

        var json = UnderCulture(Culture("de-DE"), () => JsonSerialization.Serialize(obj));
        var negativeJson = UnderCulture(Culture("sv-SE"), () => JsonSerialization.Serialize(negative));

        Assert.Contains("\"any\":{\"1.5\":\"x\"}", json);
        Assert.Contains("\"any\":{\"-5\":\"y\"}", negativeJson);
    }

    [Fact]
    public async Task KeepAnIgnorableCharacterAfterTheServerUrlSlash()
    {
        var sent = await SendUnder(
            "en-US",
            sdk => sdk.Parameters.FormQueryParamsPrimitiveAsync("test", true, 1, 1D),
            serverUrl: "https://example.com/a/\u00AD"
        );

        Assert.StartsWith("/a/%C2%AD/anything/", sent.Uri.AbsolutePath);
    }
}
