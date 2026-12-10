using Openapi.Models.Operations;
using Openapi.Utils;
using Xunit;

public class URLBuilderAdditionalShould
{
    [Theory]
    [InlineData("/anything/queryParams", "https://example.com/anything/queryParams?strParam=value")]
    [InlineData("/anything/queryParams?fixed=1", "https://example.com/anything/queryParams?fixed=1&strParam=value")]
    [InlineData("/anything/queryParams?", "https://example.com/anything/queryParams?strParam=value")]
    [InlineData("/anything/queryParams?label=why?", "https://example.com/anything/queryParams?label=why?&strParam=value")]
    [InlineData("/anything/queryParams?fixed=1#section", "https://example.com/anything/queryParams?fixed=1&strParam=value#section")]
    public void AppendQueryParamsToPathTemplateQuery(string pathTemplate, string expected)
    {
        var request = new AllowEmptyValueQueryParamsRequest { StrParam = "value" };

        var url = URLBuilder.Build("https://example.com", pathTemplate, request);

        Assert.Equal(expected, url);
    }
}
