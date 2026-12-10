#nullable enable
using Openapi;
using Openapi.Models.Shared;
using Openapi.Utils.Json;
using System.Collections.Generic;
using System.Net;
using System.Threading.Tasks;
using Xunit;

public class NullableEnumCollectionUnionAdditionalShould
{
    [Fact]
    public void RoundTripAListMemberWithNullItems()
    {
        var value = JsonSerialization.Deserialize<NullableColorSelection>("[null,\"red\"]")!;

        Assert.Equal(NullableColorSelectionType.ArrayOfNullableColor, value.Type);
        Assert.Equal(new List<NullableColor?> { null, NullableColor.Red }, value.ArrayOfNullableColor);
        Assert.Equal("[null,\"red\"]", JsonSerialization.Serialize(value));
    }

    [Fact]
    public void RoundTripAMapMemberWithNullValues()
    {
        var value = JsonSerialization.Deserialize<NullableColorMapSelection>("{\"a\":null,\"b\":\"green\"}")!;

        Assert.Equal(NullableColorMapSelectionType.MapOfNullableColor, value.Type);
        Assert.Equal(
            new Dictionary<string, NullableColor?> { ["a"] = null, ["b"] = NullableColor.Green },
            value.MapOfNullableColor
        );
        Assert.Equal("{\"a\":null,\"b\":\"green\"}", JsonSerialization.Serialize(value));
    }

    [Fact]
    public void RoundTripTheSingleValueMembers()
    {
        var color = JsonSerialization.Deserialize<NullableColorSelection>("\"green\"")!;
        var count = JsonSerialization.Deserialize<NullableColorMapSelection>("3")!;

        Assert.Equal(NullableColorSelectionType.NullableColor, color.Type);
        Assert.Equal(NullableColor.Green, color.NullableColor);
        Assert.Equal("\"green\"", JsonSerialization.Serialize(color));
        Assert.Equal(NullableColorMapSelectionType.Integer, count.Type);
        Assert.Equal(3L, count.Integer);
        Assert.Equal("3", JsonSerialization.Serialize(count));
    }

    [Fact]
    public void SerializeTheNullableItemCollectionsDirectly()
    {
        Assert.Equal(
            "[\"green\",null]",
            JsonSerialization.Serialize(new List<NullableColor?> { NullableColor.Green, null })
        );
        Assert.Equal(
            "{\"a\":null}",
            JsonSerialization.Serialize(new Dictionary<string, NullableColor?> { ["a"] = null })
        );
    }

    [Fact]
    public void KeepAnUndeclaredItemValueAsUnknown()
    {
        var list = JsonSerialization.Deserialize<NullableColorSelection>("[null,\"blue\"]")!;
        var map = JsonSerialization.Deserialize<NullableColorMapSelection>("{\"a\":\"blue\"}")!;

        Assert.True(list.IsUnknown());
        Assert.Null(list.ArrayOfNullableColor);
        Assert.Equal("[null,\"blue\"]", JsonSerialization.Serialize(list));
        Assert.True(map.IsUnknown());
        Assert.Null(map.MapOfNullableColor);
        Assert.Equal("{\"a\":\"blue\"}", JsonSerialization.Serialize(map));
    }

    [Fact]
    public async Task SendAndReadListAndMapMembersWithNullItems()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);
        var req = new NullableColorChoices
        {
            Selection = NullableColorSelection.CreateArrayOfNullableColor(
                new List<NullableColor?> { null, NullableColor.Red }
            ),
            SelectionByKey = NullableColorMapSelection.CreateMapOfNullableColor(
                new Dictionary<string, NullableColor?> { ["a"] = null, ["b"] = NullableColor.Green }
            ),
        };

        var res = await sdk.Unions.NullableColorChoicesPostAsync(req);

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal(
            "{\"selection\":[null,\"red\"],\"selectionByKey\":{\"a\":null,\"b\":\"green\"}}",
            res.Object!.Data
        );
        var echoed = res.Object.Json;
        Assert.Equal(NullableColorSelectionType.ArrayOfNullableColor, echoed.Selection.Value!.Type);
        Assert.Equal(new List<NullableColor?> { null, NullableColor.Red }, echoed.Selection.Value.ArrayOfNullableColor);
        Assert.Equal(NullableColorMapSelectionType.MapOfNullableColor, echoed.SelectionByKey!.Type);
        Assert.Equal(
            new Dictionary<string, NullableColor?> { ["a"] = null, ["b"] = NullableColor.Green },
            echoed.SelectionByKey.MapOfNullableColor
        );
    }
}
