#nullable enable
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using Xunit;

public class OpenEnumReservedMemberNamesShould
{
    public static TheoryData<string, ReservedMemberOpenEnum> StringMembers => new()
    {
        { "VALUE", ReservedMemberOpenEnum.ValueValue1 },
        { "VALUE_VALUE", ReservedMemberOpenEnum.ValueValue },
        { "OF", ReservedMemberOpenEnum.OfValue },
        { "VALUES", ReservedMemberOpenEnum.ValuesValue },
        { "TO_STRING", ReservedMemberOpenEnum.ToStringValue },
        { "IS_KNOWN", ReservedMemberOpenEnum.IsKnownValue },
        { "EQUALS", ReservedMemberOpenEnum.EqualsValue },
        { "GET_HASH_CODE", ReservedMemberOpenEnum.GetHashCodeValue },
        { "standard", ReservedMemberOpenEnum.Standard },
    };

    [Theory]
    [MemberData(nameof(StringMembers))]
    public void MapRenamedStringMembersToTheirWireValues(string wire, ReservedMemberOpenEnum member)
    {
        Assert.Equal(wire, member.Value);
        Assert.Equal(wire, member.ToString());
        Assert.True(member.IsKnown());
        Assert.Same(member, ReservedMemberOpenEnum.Of(wire));
        Assert.Same(member, JsonSerialization.Deserialize<ReservedMemberOpenEnum>("\"" + wire + "\""));
        Assert.Equal("\"" + wire + "\"", JsonSerialization.Serialize(member));
        Assert.Contains(member, ReservedMemberOpenEnum.Values());
    }

    public static TheoryData<long, ReservedMemberOpenIntEnum> IntegerMembers => new()
    {
        { 1, ReservedMemberOpenIntEnum.ValueValue },
        { 2, ReservedMemberOpenIntEnum.OfValue },
    };

    [Theory]
    [MemberData(nameof(IntegerMembers))]
    public void MapRenamedIntegerMembersToTheirWireValues(long wire, ReservedMemberOpenIntEnum member)
    {
        var json = wire.ToString(System.Globalization.CultureInfo.InvariantCulture);
        Assert.Equal(wire, member.Value);
        Assert.True(member.IsKnown());
        Assert.Same(member, ReservedMemberOpenIntEnum.Of(wire));
        Assert.Same(member, JsonSerialization.Deserialize<ReservedMemberOpenIntEnum>(json));
        Assert.Equal(json, JsonSerialization.Serialize(member));
        Assert.Contains(member, ReservedMemberOpenIntEnum.Values());
        Assert.Equal(2, ReservedMemberOpenIntEnum.Values().Length);
    }

    [Fact]
    public void SkipTheClassNameWhenRenaming()
    {
        Assert.Equal("OF", OfValue.OfValue1.Value);
        Assert.Same(OfValue.OfValue1, OfValue.Of("OF"));
    }

    [Fact]
    public void KeepUnknownValuesOpen()
    {
        var value = JsonSerialization.Deserialize<ReservedMemberOpenEnum>("\"VALUE_VALUE_VALUE\"")!;
        Assert.False(value.IsKnown());
        Assert.Equal("VALUE_VALUE_VALUE", value.Value);
    }
}
