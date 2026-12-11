#nullable enable
using Openapi;
using Openapi.Models.Errors;
using Openapi.Models.Shared;
using Openapi.Utils;
using Openapi.Utils.Json;
using Openapi.Utils.Sse;
using System;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization.Metadata;
using System.Threading;
using System.Threading.Tasks;
using Xunit;

public class UnionNullShould
{
    private const string NullItems = "{\"items\":[null]}";

    [Fact]
    public void RejectClosedUnionNullsWithJsonException()
    {
        AssertRejectedNullRead<UnionNullTaggedChoice>();
        AssertRejectedNullRead<ClosedKindChoice>();
    }

    [Fact]
    public void PreserveTheSerializerPathForARejectedCollectionElement()
    {
        var ex = Assert.Throws<JsonException>(() => JsonSerialization.Deserialize<UnionNullTaggedItems>(NullItems));

        Assert.Equal("$.items[0]", ex.Path);
        Assert.Contains(nameof(UnionNullTaggedChoice), ex.Message);
    }

    [Fact]
    public void IdentifyTheUnionWhenRejectingANullReferenceOnWrite()
    {
        AssertRejectedNullWrite<UnionNullTaggedChoice>();
        AssertRejectedNullWrite<ClosedKindChoice>();
        AssertRejectedNullWrite<Vehicle>();
        AssertRejectedNullWrite<WeaklyTypedOneOfObject>();
    }

    [Fact]
    public void PreserveNullableAndUnknownNullValues()
    {
        Assert.Null(JsonSerialization.Deserialize<TypedObjectNullableOneOf>("null"));
        Assert.Equal("null", JsonSerialization.Serialize<TypedObjectNullableOneOf?>(null));
        Assert.Equal("null", JsonSerialization.Serialize(TypedObjectNullableOneOf.CreateNull()));

        var unknown = JsonSerialization.Deserialize<Vehicle>("null");
        Assert.NotNull(unknown);
        Assert.True(unknown.IsUnknown());
        Assert.Equal("null", JsonSerialization.Serialize(unknown));
    }

    [Fact]
    public void SelectAValidSiblingAfterAClosedTaggedUnionRejectsNull()
    {
        var value = JsonSerialization.Deserialize<UnionNullListChoice>(NullItems)!;

        Assert.Null(value.SchemasUnionNullTaggedItems);
        Assert.NotNull(value.UnionNullNullableItems);
        Assert.Null(Assert.Single(value.UnionNullNullableItems.Items));
        Assert.Equal(NullItems, JsonSerialization.Serialize(value));
    }

    [Fact]
    public void KeepTheRawPayloadWhenNoOpenUnionCandidateAcceptsNull()
    {
        var value = JsonSerialization.Deserialize<UnionNullOpenListChoice>(NullItems)!;

        Assert.True(value.IsUnknown());
        Assert.Equal(NullItems, JsonSerialization.Serialize(value));
    }

    [Fact]
    public async Task WrapAnUnrecoverableResponseNullWithJsonException()
    {
        var sdk = new SDK(client: new NullItemsClient());
        var ex = await Assert.ThrowsAsync<ResponseValidationException>(() => sdk.UnionNullTaggedAsync());

        var inner = Assert.IsType<JsonException>(ex.InnerException);
        Assert.Equal("$.items[0]", inner.Path);
        Assert.Contains(nameof(UnionNullTaggedChoice), inner.Message);
    }

    [Fact]
    public async Task ReturnAValidResponseSiblingAfterAnotherCandidateRejectsNull()
    {
        var sdk = new SDK(client: new NullItemsClient());
        var response = await sdk.UnionNullChoiceAsync();

        Assert.NotNull(response.UnionNullListChoice);
        Assert.Null(response.UnionNullListChoice.SchemasUnionNullTaggedItems);
        Assert.NotNull(response.UnionNullListChoice.UnionNullNullableItems);
        Assert.Null(Assert.Single(response.UnionNullListChoice.UnionNullNullableItems.Items));
    }

    [Fact]
    public async Task RetryARejectedSseUnionNullAsPlainText()
    {
        var stream = new MemoryStream(Encoding.UTF8.GetBytes("data: null\n\n"));
        using var response = new HttpResponseMessage(HttpStatusCode.OK)
        {
            Content = new StreamContent(stream),
        };
        response.Content.Headers.ContentType = new MediaTypeHeaderValue("text/event-stream");
        var typeInfo = (JsonTypeInfo<UnionNullEvent>)JsonOptions.SerializerOptions.GetTypeInfo(typeof(UnionNullEvent));

        var ex = await Assert.ThrowsAsync<InvalidOperationException>(async () =>
        {
            await foreach (var _ in response.AsAsyncEnumerable(typeInfo))
            {
            }
        });

        Assert.StartsWith("Failed to deserialize SSE event", ex.Message);
        var inner = Assert.IsType<JsonException>(ex.InnerException);
        Assert.Contains("Missing or non-string discriminator property", inner.Message);
        Assert.False(stream.CanRead);
    }

    [Fact]
    public void WriteAndReadNullForANullableReferenceDeclaredAfterANonNullableOne()
    {
        var holder = new ReferenceOrderHolder { First = ReferenceOrderChoice.CreateStr("a"), Second = null };

        Assert.Equal("{\"first\":\"a\",\"second\":null}", JsonSerialization.Serialize(holder));
        Assert.Null(JsonSerialization.Deserialize<ReferenceOrderHolder>("{\"first\":\"a\",\"second\":null}")!.Second);
    }

    [Fact]
    public void KeepRejectingNullForTheNonNullableReference()
    {
        Assert.Throws<JsonException>(() => JsonSerialization.Serialize(new ReferenceOrderHolder { First = null! }));
        Assert.Throws<JsonException>(() => JsonSerialization.Deserialize<ReferenceOrderHolder>("{\"first\":null,\"second\":\"b\"}"));
    }

    private static void AssertRejectedNullRead<T>()
    {
        var ex = Assert.Throws<JsonException>(() => JsonSerialization.Deserialize<T>("null"));

        Assert.Contains("Cannot deserialize JSON null", ex.Message);
        Assert.Contains(typeof(T).Name, ex.Message);
        Assert.Equal("$", ex.Path);
    }

    private static void AssertRejectedNullWrite<T>()
        where T : class
    {
        var ex = Assert.Throws<InvalidOperationException>(() => JsonSerialization.Serialize<T?>(null));

        Assert.Contains("Cannot serialize null", ex.Message);
        Assert.Contains(typeof(T).Name, ex.Message);
    }

    private sealed class NullItemsClient : DefaultHttpClient
    {
        public override Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken = default) =>
            Task.FromResult(new HttpResponseMessage(HttpStatusCode.OK)
            {
                Content = new StringContent(NullItems, Encoding.UTF8, "application/json"),
                RequestMessage = request,
            });
    }
}
