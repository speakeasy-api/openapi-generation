#nullable enable
using Openapi.Models.Shared;
using System;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Text.Json.Serialization;
using Xunit;

public class EnumExtensionShould
{
    [Fact]
    public void ParseValuesWithStaticToEnum()
    {
        Assert.Equal(AccessLevel.Editor, AccessLevelExtension.ToEnum("editor"));
        Assert.Equal(HeaderIntEnum.Two, HeaderIntEnumExtension.ToEnum(2L));
        Assert.Throws<ArgumentException>(() => HeaderIntEnumExtension.ToEnum(3L));

        foreach (var extension in new[] { typeof(AccessLevelExtension), typeof(HeaderIntEnumExtension) })
        {
            var toEnum = extension.GetMethod("ToEnum", BindingFlags.Public | BindingFlags.Static)!;
            Assert.False(toEnum.IsDefined(typeof(ExtensionAttribute), false));
        }
    }

    [Fact]
    public void MapWireValuesWithoutMemberAttributes()
    {
        Assert.False(typeof(AccessLevel).GetField(nameof(AccessLevel.Editor))!.IsDefined(typeof(JsonPropertyNameAttribute), false));
    }
}
