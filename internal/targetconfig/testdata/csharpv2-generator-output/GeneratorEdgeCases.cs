#nullable enable
using Widgets.Generators.Params;
using Widgets.Generators.Union;

namespace Widgets.EdgeCases.Credentials
{
    public static class Holder
    {
        public class KeyCredentials
        {
            [SecurityParam(Scheme = true, Type = "apiKey", SubType = "header", Name = "X-\"Key\\{h}")]
            public string? HeaderKey { get; set; }
        }
    }
}

namespace Widgets.EdgeCases
{
    public static class Outer
    {
        public class NestedSecurity
        {
            [SecurityParam(Option = true)]
            public Widgets.EdgeCases.Credentials.Holder.KeyCredentials? Keys { get; set; }
        }
    }

    public class Alpha
    {
        public string? Name { get; set; }
    }

    [GenerateDiscriminatedUnionConverter(DiscriminatorField = "ki\"nd\\{k}")]
    public partial class ClosedQuotedUnion
    {
        [DiscriminatorValue("a\"b\\{c}", Factory = "CreateAlpha")]
        public Alpha? Alpha { get; set; }

        public static ClosedQuotedUnion CreateAlpha(Alpha alpha) => new() { Alpha = alpha };
    }

    [GenerateDiscriminatedUnionConverter(DiscriminatorField = "ki\"nd\\{k}", Open = true, UnknownMember = "Unknown")]
    public partial class OpenQuotedUnion
    {
        [DiscriminatorValue("a\"b\\{c}", Factory = "CreateAlpha")]
        public Alpha? Alpha { get; set; }

        [System.Text.Json.Serialization.JsonIgnore]
        public System.Text.Json.JsonElement? UnknownRaw { get; private set; }

        public static OpenQuotedUnion CreateAlpha(Alpha alpha) => new() { Alpha = alpha };

        public static OpenQuotedUnion CreateUnknown(System.Text.Json.JsonElement raw) => new() { UnknownRaw = raw };

        public bool IsUnknown() => UnknownRaw != null;
    }
}
