#nullable enable
using Openapi.Models.Shared;
using Xunit;

public class UnionTypeShould
{
    [Fact]
    public void ReturnOneInstancePerValue()
    {
        Assert.Same(NullableOneOfTwoType.Obj1, NullableOneOfTwoType.Obj1);
        Assert.Same(NullableOneOfTwoType.Obj2, NullableOneOfTwoType.FromString("obj2"));
        Assert.Same(NullableOneOfTwoType.Unknown, NullableOneOfTwoType.FromString(NullableOneOfTwoType.Unknown.Value));
        Assert.Same(NullableOneOfTwoType.Null, NullableOneOfTwoType.FromString("null"));
        Assert.NotSame(NullableOneOfTwoType.Obj1, NullableOneOfTwoType.Obj2);
        Assert.Null(typeof(NullableOneOfTwoType).GetProperty(nameof(NullableOneOfTwoType.Value))!.SetMethod);
    }
}
