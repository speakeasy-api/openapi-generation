#nullable enable
using System;
using System.Collections.Generic;
using System.Net;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using Company.Product.Feature.Subnamespace;
using Company.Product.Feature.Subnamespace.Hooks;
using Company.Product.Feature.Subnamespace.Models.Errors;
using Company.Product.Feature.Subnamespace.Utils;
using Xunit;

public class HooksAdditionalShould
{
    private sealed class SendFailure : Exception {}

    private sealed class FailingClient : ISDKHttpClient
    {
        public Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, SdkCancellationToken cancellationToken = default)
        {
            throw new SendFailure();
        }

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request)
        {
            return Task.FromResult(request);
        }
    }

    private sealed class HookRecorder : IAfterSuccessHook, IAfterErrorHook
    {
        public List<HttpStatusCode> SuccessStatusCodes { get; } = new List<HttpStatusCode>();
        public int ErrorCalls { get; private set; }

        public Task<HttpResponseMessage> AfterSuccessAsync(AfterSuccessContext hookCtx, HttpResponseMessage response)
        {
            SuccessStatusCodes.Add(response.StatusCode);
            return Task.FromResult(response);
        }

        public Task<(HttpResponseMessage?, Exception?)> AfterErrorAsync(AfterErrorContext hookCtx, HttpResponseMessage? response, Exception? error)
        {
            ErrorCalls++;
            if (error is SendFailure || (response != null && (int)response.StatusCode == 418))
            {
                return Task.FromResult<(HttpResponseMessage?, Exception?)>((new HttpResponseMessage(HttpStatusCode.OK), null));
            }
            return Task.FromResult((response, error));
        }
    }

    private static async Task<HookRecorder> RecordHooks(Func<SDK, Task> call, ISDKHttpClient? client = null)
    {
        var recorder = new HookRecorder();
        var sdk = new SDK(apiKeyAuth: "token", serverUrl: CommonHelpers.HttpBinUrl, client: client);
        sdk.SDKConfiguration.Hooks.RegisterAfterSuccessHook(recorder);
        sdk.SDKConfiguration.Hooks.RegisterAfterErrorHook(recorder);
        await call(sdk);
        return recorder;
    }

    [Fact]
    public async Task CallAfterSuccessHookPerFixFlag()
    {
        var errorStatus = await RecordHooks(sdk => Assert.ThrowsAsync<APIException>(() => sdk.Errors.StatusGetXSpeakeasyErrorsAsync(400)));
        var errorStatusReplacedWithOk = await RecordHooks(sdk => sdk.Errors.StatusGetDefaultErrorAsync(418));
        var sendFailureReplacedWithOk = await RecordHooks(sdk => sdk.Errors.StatusGetXSpeakeasyErrorsAsync(200), new FailingClient());
        var success = await RecordHooks(sdk => sdk.Errors.StatusGetXSpeakeasyErrorsAsync(200));

        Assert.Equal(1, errorStatus.ErrorCalls);
        Assert.Equal(1, errorStatusReplacedWithOk.ErrorCalls);
        Assert.Equal(1, sendFailureReplacedWithOk.ErrorCalls);
        Assert.Equal(0, success.ErrorCalls);
        if (Compat.SkipAfterSuccessHookOnError)
        {
            Assert.Empty(errorStatus.SuccessStatusCodes);
            Assert.Empty(errorStatusReplacedWithOk.SuccessStatusCodes);
            Assert.Empty(sendFailureReplacedWithOk.SuccessStatusCodes);
        }
        else
        {
            Assert.Equal(new[] { HttpStatusCode.BadRequest }, errorStatus.SuccessStatusCodes);
            Assert.Equal(new[] { HttpStatusCode.OK }, errorStatusReplacedWithOk.SuccessStatusCodes);
            Assert.Equal(new[] { HttpStatusCode.OK }, sendFailureReplacedWithOk.SuccessStatusCodes);
        }
        Assert.Equal(new[] { HttpStatusCode.OK }, success.SuccessStatusCodes);
    }
}
