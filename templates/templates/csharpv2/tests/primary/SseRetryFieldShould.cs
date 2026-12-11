using Openapi.Utils.Sse;
using Xunit;

public class SseRetryFieldShould
{
    private static int? ParseRetry(string line)
    {
        var parser = new SseStreamParser();
        parser.Parse(line);
        parser.Parse("data: payload");
        var sseEvent = parser.Parse("");
        Assert.NotNull(sseEvent);
        return sseEvent!.Retry;
    }

    [Fact]
    public void AcceptAsciiDigits()
    {
        Assert.Equal(1000, ParseRetry("retry: 1000"));
    }

    [Theory]
    [InlineData("retry: 1000\0")]
    [InlineData("retry: +1000")]
    [InlineData("retry:  1000")]
    [InlineData("retry: 1000 ")]
    [InlineData("retry:")]
    [InlineData("retry: 99999999999")]
    public void IgnoreInvalidValues(string line)
    {
        Assert.Null(ParseRetry(line));
    }
}
