#nullable enable
using No_Security.API.Models.Shared;
using System.Text.Json;
using Xunit;

public class DateTimeLenientAdditionalShould
{
    private const string NonIso8601ActiveAt = "{\"activeAt\":\"1/2/2024\",\"status\":\"active\",\"userId\":\"user-1\"}";

    [Fact]
    public void SkipNonIso8601DateTimeDuringLenientConstruct()
    {
        var obj = Compat.ConstructUnvalidated<ObjectWithOpenEnumStatus1>(NonIso8601ActiveAt);

        Assert.NotNull(obj);
        Assert.Null(obj!.ActiveAt);
        Assert.Equal(ObjectWithOpenEnumStatus1Status.Active, obj.Status);
        Assert.Equal("user-1", obj.UserId);
    }

    [Fact]
    public void RejectNonIso8601DateTimeDuringStrictDeserialize()
    {
        Assert.Throws<JsonException>(() => Compat.DeserializeJson<ObjectWithOpenEnumStatus1>(NonIso8601ActiveAt));
    }
}
