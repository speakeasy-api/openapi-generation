#nullable enable
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using Xunit;

public class UnionSelectionOrderShould
{
    [Fact]
    public void PreferGenuineVariantOverUnknownOneWithFewerNestedUnknowns()
    {
        var union = JsonSerialization.Deserialize<SelectionKnownOverUnknown>(
            """{"kind":"z","value":{"kind":"z"},"other":{"kind":"z"}}"""
        )!;

        Assert.Null(union.KindChoice);
        Assert.NotNull(union.SelectionKindPair);
        Assert.True(union.SelectionKindPair.Value!.IsUnknown());
        Assert.True(union.SelectionKindPair.Other!.IsUnknown());
    }

    [Fact]
    public void PreferMoreMatchedPropertiesOverFewerUndeclaredOnes()
    {
        var union = JsonSerialization.Deserialize<SelectionMatchedOverOverflow>(
            """{"item":{"name":"n","a":1,"b":2}}"""
        )!;

        Assert.Null(union.SelectionLooseItem);
        Assert.NotNull(union.SelectionTypedItem);
    }

    [Fact]
    public void PreferFewerUndeclaredPropertiesOverFewerMissingOnes()
    {
        var union = JsonSerialization.Deserialize<SelectionOverflowOverMissing>("""{"item":{"a":1}}""")!;

        Assert.Null(union.SelectionTypedItem);
        Assert.NotNull(union.SelectionLooseItemWithExtras);
    }

    [Fact]
    public void PreferFewerMissingPropertiesOverDeclarationOrder()
    {
        var union = JsonSerialization.Deserialize<SelectionMissingOverOrder>("""{"name":"n"}""")!;

        Assert.Null(union.SelectionNameNote);
        Assert.NotNull(union.SelectionName);
    }

    [Fact]
    public void ResolveTiesByDeclarationOrder()
    {
        var tie = JsonSerialization.Deserialize<SelectionTie>("""{"name":"n"}""")!;
        var reversed = JsonSerialization.Deserialize<SelectionTieReversed>("""{"name":"n"}""")!;

        Assert.NotNull(tie.SelectionName);
        Assert.Null(tie.SelectionNameCopy);
        Assert.NotNull(reversed.SelectionNameCopy);
        Assert.Null(reversed.SelectionName);
    }
}
