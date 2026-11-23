#nullable enable
using Openapi;
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading.Tasks;
using Xunit;

public class RequiredOnWriteShould
{
    [Fact]
    public void RejectRequiredMemberSetToNull()
    {
        var ex = Assert.Throws<JsonException>(() => JsonSerialization.Serialize(new FilteredFields { DisplayName = null! }));

        Assert.Contains("displayName", ex.Message);
    }

    [Fact]
    public void RejectRequiredMemberOfNestedModelSetToNull()
    {
        var model = new FilteredFields { DisplayName = "root", Child = new FilteredFields { DisplayName = null! } };

        Assert.Throws<JsonException>(() => JsonSerialization.Serialize(model));
    }

    [Fact]
    public void WriteNullForRequiredNullableMemberAndOmitOptionalNullMembers()
    {
        var json = JsonSerialization.Serialize(new FilteredFields { DisplayName = "root", WithDefault = null });

        AssertJson("""{"displayName":"root","kind":"filtered","nullDefault":null,"requiredNullable":null}""", json);
    }

    [Fact]
    public void RejectRequiredOpenUnionCarryingJsonNull()
    {
        using var document = JsonDocument.Parse("null");
        var holder = new OpenKindHolder { Value = KindChoice.CreateUnknown(document.RootElement.Clone()) };

        Assert.Throws<JsonException>(() => JsonSerialization.Serialize(holder));
    }

    [Fact]
    public void WriteNullForRequiredNullableOpenUnionCarryingJsonNull()
    {
        using var document = JsonDocument.Parse("null");
        var holder = new NullableOpenKindHolder { Value = KindChoice.CreateUnknown(document.RootElement.Clone()) };

        Assert.Equal("""{"value":null}""", JsonSerialization.Serialize(holder));
    }

    [Fact]
    public void RejectRequiredMemberCarryingJsonNullElement()
    {
        using var document = JsonDocument.Parse("null");

        Assert.Throws<JsonException>(() => JsonSerialization.Serialize(new SmartUnionAnyFieldB { B = document.RootElement.Clone() }));
    }

    [Fact]
    public void RejectRequiredMemberCarryingJsonNullDocument()
    {
        using var document = JsonDocument.Parse("null");

        Assert.Throws<JsonException>(() => JsonSerialization.Serialize(new SmartUnionAnyFieldB { B = document }));
    }

    [Fact]
    public void WriteNullForRequiredNullableMemberCarryingJsonNullElement()
    {
        using var document = JsonDocument.Parse("null");
        var model = new OneOfGenerationStressTest { Any = 1, NullableAny = document.RootElement.Clone() };

        Assert.Equal(NullableAnyNullJson, JsonSerialization.Serialize(model));
    }

    [Fact]
    public void WriteNullForRequiredNullableMemberCarryingJsonNullDocument()
    {
        using var document = JsonDocument.Parse("null");
        var model = new OneOfGenerationStressTest { Any = 1, NullableAny = document };

        Assert.Equal(NullableAnyNullJson, JsonSerialization.Serialize(model));
    }

    [Fact]
    public async Task RejectRequestBodyBeforeSendingIt()
    {
        var client = new CapturingHttpClient();
        var sdk = new SDK(client: client);
        var body = Helpers.CreateSimpleObject();
        body.Str = null!;

        await Assert.ThrowsAnyAsync<JsonException>(() => sdk.RequestBodies.RequestBodyPostApplicationJsonSimpleAsync(body));
        Assert.Empty(client.Requests);
    }

    private const string NullableAnyNullJson =
        """{"any":1,"nullableAny":null,"oneOfFromArrayOfTypes":null,"oneOfSameType":null}""";

    private static void AssertJson(string expected, string actual)
    {
        Assert.True(JsonNode.DeepEquals(JsonNode.Parse(expected), JsonNode.Parse(actual)), actual);
    }
}
