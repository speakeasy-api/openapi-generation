#nullable enable
using Openapi;
using Openapi.Models.Shared;
using System;
using System.Text;
using System.Threading.Tasks;
using Xunit;

public class JsonEncodedValuePartsAdditionalShould
{
    private static JsonEncodedValueParts AllSet() =>
        new JsonEncodedValueParts()
        {
            Count = 42,
            Enabled = false,
            Ratio = 0.5,
            Kind = JsonEncodedPartKind.Large,
            StartDate = new DateOnly(2024, 1, 2),
            Limit = 0,
        };

    [Fact]
    public async Task SendJsonPartForEverySetValueTypeField()
    {
        var client = new CapturingHttpClient();
        var sdk = new SDK(client: client);

        await sdk.RequestBodies.JsonEncodedValuePartsMultipartAsync(AllSet());

        var sent = Assert.Single(client.Requests);
        Assert.Equal("multipart/form-data", sent.ContentType);
        Assert.Collection(
            sent.Parts,
            part => AssertPart(part, "count", "42"),
            part => AssertPart(part, "enabled", "false"),
            part => AssertPart(part, "kind", "\"large\""),
            part => AssertPart(part, "limit", "0"),
            part => AssertPart(part, "ratio", "0.5"),
            part => AssertPart(part, "startDate", "\"2024-01-02\"")
        );
    }

    [Fact]
    public async Task OmitJsonPartForUnsetValueTypeFields()
    {
        var client = new CapturingHttpClient();
        var sdk = new SDK(client: client);

        await sdk.RequestBodies.JsonEncodedValuePartsMultipartAsync(
            new JsonEncodedValueParts() { Count = 7, Limit = null }
        );

        var sent = Assert.Single(client.Requests);
        Assert.Equal("multipart/form-data", sent.ContentType);
        var part = Assert.Single(sent.Parts);
        AssertPart(part, "count", "7");
    }

    [Fact]
    public async Task SendJsonFormFieldForEverySetValueTypeField()
    {
        var client = new CapturingHttpClient();
        var sdk = new SDK(client: client);

        await sdk.RequestBodies.JsonEncodedValuePartsFormAsync(AllSet());

        var sent = Assert.Single(client.Requests);
        Assert.Equal("application/x-www-form-urlencoded", sent.ContentType);
        Assert.Equal(
            "count=42&enabled=false&kind=%22large%22&limit=0&ratio=0.5&startDate=%222024-01-02%22",
            sent.Body
        );
    }

    [Fact]
    public async Task OmitJsonFormFieldForUnsetValueTypeFields()
    {
        var client = new CapturingHttpClient();
        var sdk = new SDK(client: client);

        await sdk.RequestBodies.JsonEncodedValuePartsFormAsync(
            new JsonEncodedValueParts() { Enabled = true, Limit = null }
        );

        var sent = Assert.Single(client.Requests);
        Assert.Equal("enabled=true", sent.Body);
    }

    private static void AssertPart(SentPart part, string name, string json)
    {
        Assert.Equal(name, part.Name);
        Assert.Null(part.FileName);
        Assert.Equal(json, Encoding.UTF8.GetString(part.Bytes));
    }
}
