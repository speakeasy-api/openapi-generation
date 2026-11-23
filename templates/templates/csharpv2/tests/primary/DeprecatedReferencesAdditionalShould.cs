#nullable enable
using Openapi;
using Openapi.Models.Operations;
using Openapi.Models.Shared;
using System;
using System.Collections.Generic;
using System.Net;
using System.Text;
using System.Threading.Tasks;
using Xunit;

public class DeprecatedReferencesAdditionalShould
{
    [Fact]
    public async Task SendAndReadModelsThatReferenceDeprecatedSchemas()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);
        var req = new GadgetCollection
        {
            Gadgets = new List<LegacyGadget> { new LegacyGadget { Kind = "legacy", Name = "first" } },
            Kinds = new List<LegacyGadgetKind> { LegacyGadgetKind.Small, LegacyGadgetKind.Large },
            ByName = new Dictionary<string, LegacyGadget> { ["second"] = new LegacyGadget { Kind = "legacy", Name = "second" } },
            Choice = GadgetChoice.CreateLegacyGadget(new LegacyGadget { Kind = "legacy", Name = "third" }),
            Tagged = TaggedGadget.CreateLegacy(new LegacyGadget { Kind = "legacy", Name = "fourth" }),
        };

        var res = await sdk.RequestBodies.GadgetCollectionPostAsync(req, LegacyGadgetKind.Large);

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal("large", res.Object!.Args["kind"]);
        var echoed = res.Object.Json;
        Assert.Equal("first", Assert.Single(echoed.Gadgets!).Name);
        Assert.Equal(new List<LegacyGadgetKind> { LegacyGadgetKind.Small, LegacyGadgetKind.Large }, echoed.Kinds);
        Assert.Equal("second", echoed.ByName!["second"].Name);
        Assert.Equal(GadgetChoiceType.LegacyGadget, echoed.Choice!.Type);
        Assert.Equal("third", echoed.Choice.LegacyGadget!.Name);
        Assert.Equal(TaggedGadgetType.Legacy, echoed.Tagged!.Type);
        Assert.Equal("fourth", echoed.GetTaggedLegacy()!.Name);
    }

    [Fact]
    public async Task ApplyDeprecatedBasicSchemeAlone()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);

        var res = await sdk.Auth.GadgetSecurityBasicAsync(new GadgetSecurityBasicSecurity { Username = "user", Password = "pass" });

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal(BasicHeader("user", "pass"), res.Object!.Headers["Authorization"]);
    }

    [Fact]
    public async Task ApplyDeprecatedBasicSchemeWithApiKey()
    {
        var sdk = new SDK(serverUrl: Helpers.HttpBinUrl);
        var security = new GadgetSecurityCompositeSecurity
        {
            ApiKeyAuthNew = "key",
            LegacyGadgetBasic = new SchemeLegacyGadgetBasic { Username = "user", Password = "pass" },
        };

        var res = await sdk.Auth.GadgetSecurityCompositeAsync(security);

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal(BasicHeader("user", "pass"), res.Object!.Headers["Authorization"]);
        Assert.Equal("key", res.Object.Headers["X-Api-Key"]);
    }

    private static string BasicHeader(string username, string password) =>
        "Basic " + Convert.ToBase64String(Encoding.UTF8.GetBytes($"{username}:{password}"));
}
