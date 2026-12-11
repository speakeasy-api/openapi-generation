#nullable enable
using Openapi;
using Openapi.Models.Errors;
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using System.Net;
using System.Net.Http;
using System.Threading.Tasks;
using Xunit;

public class InheritedMemberNamesShould
{
    private const string ModelJson =
        "{\"equals\":\"a\",\"getHashCode\":2,\"getType\":\"d\",\"kind\":\"GET_TYPE\",\"memberwiseClone\":true,\"referenceEquals\":\"f\",\"toString\":\"c\"}";

    [Fact]
    public void RoundTripPropertiesNamedLikeObjectMembers()
    {
        var value = JsonSerialization.Deserialize<InheritedMemberNames>(ModelJson)!;

        Assert.Equal("a", value.EqualsValue);
        Assert.Equal(2L, value.GetHashCodeValue);
        Assert.Equal("c", value.ToStringValue);
        Assert.Equal("d", value.GetTypeValue);
        Assert.True(value.MemberwiseCloneValue);
        Assert.Equal("f", value.ReferenceEqualsValue);
        Assert.Same(InheritedMemberOpenEnum.GetTypeValue, value.Kind);
        Assert.Equal(ModelJson, JsonSerialization.Serialize(value));
    }

    [Fact]
    public void KeepTheInheritedObjectMembers()
    {
        var value = new InheritedMemberNames { EqualsValue = "a" };
        var other = new InheritedMemberNames { EqualsValue = "a" };

        Assert.True(value.Equals(value));
        Assert.False(value.Equals(other));
        Assert.Equal(typeof(InheritedMemberNames), value.GetType());
        Assert.Equal(typeof(InheritedMemberNames).FullName, value.ToString());
    }

    public static TheoryData<string, InheritedMemberOpenEnum> OpenEnumMembers => new()
    {
        { "GET_TYPE", InheritedMemberOpenEnum.GetTypeValue },
        { "MEMBERWISE_CLONE", InheritedMemberOpenEnum.MemberwiseCloneValue },
        { "REFERENCE_EQUALS", InheritedMemberOpenEnum.ReferenceEqualsValue },
        { "standard", InheritedMemberOpenEnum.Standard },
    };

    [Theory]
    [MemberData(nameof(OpenEnumMembers))]
    public void MapRenamedOpenEnumMembersToTheirWireValues(string wire, InheritedMemberOpenEnum member)
    {
        Assert.Equal(wire, member.Value);
        Assert.True(member.IsKnown());
        Assert.Same(member, InheritedMemberOpenEnum.Of(wire));
        Assert.Same(member, JsonSerialization.Deserialize<InheritedMemberOpenEnum>("\"" + wire + "\""));
        Assert.Equal("\"" + wire + "\"", JsonSerialization.Serialize(member));
        Assert.Equal(typeof(InheritedMemberOpenEnum), member.GetType());
    }

    [Fact]
    public void KeepExceptionMembersApartFromTheErrorPayload()
    {
        var payload = JsonSerialization.Deserialize<InheritedMemberNamesErrorPayload>(
            "{\"message\":\"m\",\"source\":\"s\",\"helpLink\":\"h\",\"stackTrace\":\"t\",\"equals\":\"e\",\"getType\":\"g\"}"
        )!;
        using var request = new HttpRequestMessage(HttpMethod.Post, "http://localhost/anything/inheritedMemberNames");
        using var response = new HttpResponseMessage(HttpStatusCode.UnprocessableEntity);

        var error = new InheritedMemberNamesError(payload, request, response, "{}");

        Assert.StartsWith("m.", error.Message);
        Assert.Equal("s", error.Payload.Source);
        Assert.Equal("h", error.Payload.HelpLink);
        Assert.Equal("t", error.Payload.StackTrace);
        Assert.Equal("e", error.Payload.EqualsValue);
        Assert.Equal("g", error.Payload.GetTypeValue);
        Assert.Null(error.HelpLink);
        Assert.Null(error.StackTrace);
        Assert.Equal(typeof(InheritedMemberNamesError), error.GetType());
    }

    [Fact]
    public void RenamePastAClassNamedLikeTheRenamedMember()
    {
        var value = JsonSerialization.Deserialize<GetTypeValue>("{\"getType\":\"x\"}")!;

        Assert.Equal("x", value.GetTypeValueValue);
        Assert.Equal("{\"getType\":\"x\"}", JsonSerialization.Serialize(value));
    }

    [Fact]
    public async Task SendAClassNamedLikeTheRenamedMember()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.EqualsValue.InheritedMemberNameClassPostAsync(new GetTypeValue { GetTypeValueValue = "x" });

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal("{\"getType\":\"x\"}", res.Object!.Data);
        Assert.Equal("x", res.Object.Json.GetTypeValueValue);
    }

    [Fact]
    public void SetTheUnionDiscriminatorThroughTheRenamedPropertyOfTheVariant()
    {
        var choice = InheritedMemberNameChoice.CreateFirst(new GetTypeValue());

        Assert.Equal("first", choice.GetTypeValue!.GetTypeValueValue);
        var json = JsonSerialization.Serialize(choice);
        Assert.Equal("{\"getType\":\"first\"}", json);

        var value = JsonSerialization.Deserialize<InheritedMemberNameChoice>(json)!;
        Assert.Equal(InheritedMemberNameChoiceType.First, value.Type);
        Assert.Equal("first", value.GetTypeValue!.GetTypeValueValue);
    }

    [Fact]
    public void RenameAUnionVariantPastTheUnionClassName()
    {
        const string json = "{\"getType\":\"clone\"}";
        var value = JsonSerialization.Deserialize<MemberwiseCloneValue>(json)!;

        Assert.Equal(MemberwiseCloneValueType.Clone, value.Type);
        Assert.Equal("clone", value.MemberwiseCloneValueValue!.GetTypeValue);
        Assert.Equal(json, JsonSerialization.Serialize(value));
    }

    [Fact]
    public void RenameAnErrorUnionVariantPastTheUnionClassName()
    {
        var value = JsonSerialization.Deserialize<GetHashCodeValuePayload>(
            "{\"kind\":\"hash\",\"detail\":\"d\"}"
        )!;

        Assert.Equal(GetHashCodeValuePayloadType.Hash, value.Type);
        Assert.Equal("d", value.GetHashCodeValuePayloadValue!.Detail);
        Assert.Null(value.InheritedMemberNameProblemPayload);

        var created = GetHashCodeValuePayload.CreateHash(new GetHashCodePayload { Kind = "", Detail = "d" });
        Assert.Equal("hash", created.GetHashCodeValuePayloadValue!.Kind);
        Assert.Equal("{\"detail\":\"d\",\"kind\":\"hash\"}", JsonSerialization.Serialize(created));
    }

    [Fact]
    public async Task SendAUnionWhoseVariantIsNamedLikeTheRenamedMember()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.EqualsValue.InheritedMemberNameChoicePostAsync(
            InheritedMemberNameChoice.CreateFirst(new GetTypeValue())
        );

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal("{\"getType\":\"first\"}", res.Object!.Data);
        Assert.Equal("first", res.Object.Json.GetTypeValue!.GetTypeValueValue);
    }

    [Fact]
    public async Task SendMembersNamedLikeObjectMembersUnderTheirWireNames()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);
        var body = new InheritedMemberNames
        {
            EqualsValue = "a",
            ToStringValue = "c",
            Kind = InheritedMemberOpenEnum.MemberwiseCloneValue,
        };

        var res = await sdk.EqualsValue.InheritedMemberNamesPostAsync(body, toString: "q");

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal("{\"equals\":\"a\",\"kind\":\"MEMBERWISE_CLONE\",\"toString\":\"c\"}", res.Object!.Data);
        Assert.Equal("q", res.Object.Args.ToStringValue);
        Assert.Equal("a", res.Object.Json.EqualsValue);
        Assert.Equal("c", res.Object.Json.ToStringValue);
        Assert.Same(InheritedMemberOpenEnum.MemberwiseCloneValue, res.Object.Json.Kind);
    }
}
