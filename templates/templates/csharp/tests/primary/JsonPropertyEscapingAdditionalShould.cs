#nullable enable
using Openapi.Hooks;
using Openapi.Models.Shared;
using Openapi.Utils;
using Xunit;

public class JsonPropertyEscapingAdditionalShould
{
    [Theory]
    [InlineData(JsonPropertyEscapedEnum.SayHi, "say \"hi\"", "\"say \\\"hi\\\"\"")]
    [InlineData(JsonPropertyEscapedEnum.WriteBack, "write\\back", "\"write\\\\back\"")]
    public void RoundTripEnumValuesWithEscapedCharacters(
        JsonPropertyEscapedEnum member,
        string value,
        string json
    )
    {
        Assert.Equal(value, member.Value());
        Assert.Equal(member, JsonPropertyEscapedEnumExtension.ToEnum(value));
        Assert.Equal(json, Utilities.SerializeJSON(member));
        Assert.Equal(member, ResponseBodyDeserializer.Deserialize<JsonPropertyEscapedEnum>(json));
    }

    [Theory]
    [InlineData(OAuth2Scope.QuotedScope, "quoted\"scope")]
    [InlineData(OAuth2Scope.WriteBack, "write\\back")]
    public void RoundTripOAuth2ScopesWithEscapedCharacters(OAuth2Scope scope, string value)
    {
        Assert.Equal(value, scope.Value());
        Assert.Equal(scope, OAuth2ScopeExtension.ToEnum(value));
    }
}
