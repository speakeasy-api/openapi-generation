#nullable enable
using System;
using System.Collections.Generic;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Reflection;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using NodaTime;
using Speakeasy.Client.Credentials;
using Speakeasy.Client.Credentials.Models.Components;
using Speakeasy.Client.Credentials.Models.Errors;
using Speakeasy.Client.Credentials.Models.Requests;
using Speakeasy.Client.Credentials.Utils;
using Speakeasy.Client.Credentials.Utils.Retries;
using Xunit;

public class MethodSignatureParamsObjectShould
{
    [Fact]
    public async Task RequiredArgsPositionalOptionalInOptions()
    {
        var client = new RecordingHttpClient();
        var sdk = NewSdk(client);

        await sdk.MethodSignature.UpdateSignatureWidgetAsync("w1", "fast", "r2", new() { Tag = "t1", Body = new SignatureWidget { Shared = "s1" } });
        await sdk.MethodSignature.UpdateSignatureWidgetAsync("w2", "slow", null);

        var first = client.Requests[0];
        Assert.Equal(HttpMethod.Put, first.Method);
        Assert.Equal("/signature/widgets/w1", first.Uri.AbsolutePath);
        Assert.Equal(new[] { "mode=fast", "revision=r2", "tag=t1" }, QueryPairs(first.Uri));
        Assert.Equal("{\"shared\":\"s1\"}", first.Body);

        var second = client.Requests[1];
        Assert.Equal("/signature/widgets/w2", second.Uri.AbsolutePath);
        Assert.Equal(new[] { "mode=slow" }, QueryPairs(second.Uri));
        Assert.Null(second.Body);
    }

    [Fact]
    public async Task OnlyOptionalParamsCompileWithAndWithoutOptions()
    {
        var client = new RecordingHttpClient();
        var sdk = NewSdk(client);

        await sdk.MethodSignature.ListSignatureWidgetsAsync();
        await sdk.MethodSignature.ListSignatureWidgetsAsync(new() { Limit = 3 });

        Assert.Equal(2, client.Requests.Count);
        Assert.Contains("limit=10", QueryPairs(client.Requests[0].Uri));
        Assert.Contains("limit=3", QueryPairs(client.Requests[1].Uri));
    }

    [Fact]
    public async Task RequiredBodyPositional()
    {
        var client = new RecordingHttpClient();
        var sdk = NewSdk(client);

        await sdk.MethodSignature.CreateSignatureWidgetAsync(new SignatureWidget { Shared = "created" });
        Assert.Equal("{\"shared\":\"created\"}", Assert.Single(client.Requests).Body);

        var ex = await Assert.ThrowsAsync<ArgumentNullException>(() => sdk.MethodSignature.CreateSignatureWidgetAsync(null!));
        Assert.Equal("body", ex.ParamName);
        Assert.Single(client.Requests);
    }

    [Fact]
    public async Task OptionalBodyPresenceWrapped()
    {
        var client = new RecordingHttpClient();
        var sdk = NewSdk(client);
        var widget = new SignatureWidget { Shared = "w" };

        await sdk.MethodSignature.UpdateSignatureWidgetAsync("w1", "m", "r");
        await sdk.MethodSignature.UpdateSignatureWidgetAsync("w1", "m", "r", new() { Tag = "t" });
        await sdk.MethodSignature.UpdateSignatureWidgetAsync("w1", "m", "r", new() { Body = null });
        await sdk.MethodSignature.UpdateSignatureWidgetAsync("w1", "m", "r", new() { Body = widget });
        Assert.Equal(new string?[] { null, null, null, "{\"shared\":\"w\"}" }, Bodies(client));

        client.Requests.Clear();
        await sdk.MethodSignature.PutSignaturePlainDefaultAsync("p1");
        await sdk.MethodSignature.PutSignaturePlainDefaultAsync("p1", new());
        await sdk.MethodSignature.PutSignaturePlainDefaultAsync("p1", new() { Body = null });
        await sdk.MethodSignature.PutSignaturePlainDefaultAsync("p1", new() { Body = "text" });
        Assert.Equal(new string?[] { null, null, null, "text" }, Bodies(client));

        client.Requests.Clear();
        await sdk.MethodSignature.PutSignatureJsonDefaultAsync("j1");
        await sdk.MethodSignature.PutSignatureJsonDefaultAsync("j1", new());
        await sdk.MethodSignature.PutSignatureJsonDefaultAsync("j1", new() { Body = null });
        await sdk.MethodSignature.PutSignatureJsonDefaultAsync("j1", new() { Body = "text" });
        Assert.Equal(new string?[] { null, null, null, "\"text\"" }, Bodies(client));
    }

    [Fact]
    public async Task OptionalBodyPresenceBodyOnly()
    {
        var client = new RecordingHttpClient();
        var sdk = NewSdk(client);

        await sdk.MethodSignature.PutSignatureWidgetBodyAsync();
        await sdk.MethodSignature.PutSignatureWidgetBodyAsync(new());
        await sdk.MethodSignature.PutSignatureWidgetBodyAsync(new() { Body = null });
        await sdk.MethodSignature.PutSignatureWidgetBodyAsync(new() { Body = new SignatureWidget { Shared = "b" } });

        Assert.Equal(new string?[] { null, null, null, "{\"shared\":\"b\"}" }, Bodies(client));
    }

    [Fact]
    public async Task OptionalNonNullableBodyUnsetSendsNoContent()
    {
        var client = new RecordingHttpClient();
        var sdk = NewSdk(client);

        await sdk.MethodSignature.PatchSignatureWidgetAsync("w1");
        await sdk.MethodSignature.PatchSignatureWidgetAsync("w1", new());
        await sdk.MethodSignature.PatchSignatureWidgetAsync("w1", new() { Body = null });
        await sdk.MethodSignature.PatchSignatureWidgetAsync("w1", new() { Body = new SignatureWidget { Shared = "p" } });
        Assert.Equal(new string?[] { null, null, null, "{\"shared\":\"p\"}" }, Bodies(client));

        client.Requests.Clear();
        await sdk.MethodSignature.PatchSignaturePlainDefaultAsync("p1");
        await sdk.MethodSignature.PatchSignaturePlainDefaultAsync("p1", new());
        await sdk.MethodSignature.PatchSignaturePlainDefaultAsync("p1", new() { Body = null });
        await sdk.MethodSignature.PatchSignaturePlainDefaultAsync("p1", new() { Body = "text" });
        Assert.Equal(new string?[] { null, null, null, "text" }, Bodies(client));
    }

    [Fact]
    public async Task RetryConfigFromOptions()
    {
        var client = new RecordingHttpClient(_ => null);
        var sdk = NewSdk(client);

        var res = await sdk.MethodSignature.GetSignatureRetriesAsync(Guid.NewGuid().ToString(), new() { NumRetries = 2 });
        Assert.Equal(2, res.Object!.Retries);
        Assert.Equal(2, client.Requests.Count);

        client.Requests.Clear();
        await Assert.ThrowsAsync<APIException>(() => sdk.MethodSignature.GetSignatureRetriesAsync(
            Guid.NewGuid().ToString(),
            new() { NumRetries = 2, RetryConfig = new RetryConfig(RetryConfig.RetryStrategy.NONE) }
        ));
        Assert.Single(client.Requests);
    }

    [Fact]
    public async Task ServerUrlFromOptions()
    {
        var client = new RecordingHttpClient(_ => null);
        var sdk = NewSdk(client);

        var res = await sdk.MethodSignature.GetSignatureRetriesAsync(
            Guid.NewGuid().ToString(),
            new() { NumRetries = 1, ServerUrl = LoopbackServerUrl }
        );

        Assert.Equal(HttpStatusCode.OK, res.HttpMeta.Response.StatusCode);
        Assert.Equal("127.0.0.1", Assert.Single(client.Requests).Uri.Host);
    }

    [Fact]
    public async Task GlobalFromOptionsElseSdkConfig()
    {
        var client = new RecordingHttpClient();
        var sdk = NewSdk(client, globalQueryParam: "from-sdk");

        await sdk.MethodSignature.GetSignatureGlobalsAsync();
        await sdk.MethodSignature.GetSignatureGlobalsAsync(new() { GlobalQueryParam = "from-options" });

        Assert.Equal(new[] { "globalQueryParam=from-sdk" }, QueryPairs(client.Requests[0].Uri));
        Assert.Equal(new[] { "globalQueryParam=from-options" }, QueryPairs(client.Requests[1].Uri));
    }

    [Fact]
    public async Task DefaultedGlobalFromOptionsElseSdkConfigElseSchemaDefault()
    {
        var client = new RecordingHttpClient();
        var unconfigured = NewSdk(client);
        var configured = NewSdk(client, signatureLabel: "from-sdk", signatureCount: 3, signatureShade: SignatureShade.Red);

        await unconfigured.MethodSignature.GetSignatureGlobalDefaultsAsync();
        await unconfigured.MethodSignature.GetSignatureGlobalDefaultsAsync(new() { SignatureLabel = null, SignatureCount = null, SignatureShade = null });
        await configured.MethodSignature.GetSignatureGlobalDefaultsAsync();
        await configured.MethodSignature.GetSignatureGlobalDefaultsAsync(new() { SignatureLabel = null, SignatureCount = null, SignatureShade = null });
        await configured.MethodSignature.GetSignatureGlobalDefaultsAsync(new() { SignatureLabel = "plain", SignatureCount = 0, SignatureShade = SignatureShade.Blue });

        var defaults = new[] { "signatureLabel=plain", "signatureCount=7", "signatureShade=blue" };
        var sdkValues = new[] { "signatureLabel=from-sdk", "signatureCount=3", "signatureShade=red" };
        Assert.Equal(defaults, QueryPairs(client.Requests[0].Uri));
        Assert.Equal(defaults, QueryPairs(client.Requests[1].Uri));
        Assert.Equal(sdkValues, QueryPairs(client.Requests[2].Uri));
        Assert.Equal(sdkValues, QueryPairs(client.Requests[3].Uri));
        Assert.Equal(new[] { "signatureLabel=plain", "signatureCount=0", "signatureShade=blue" }, QueryPairs(client.Requests[4].Uri));
    }

    [Fact]
    public async Task UnsetOrNullOptionKeepsRequestDefault()
    {
        var client = new RecordingHttpClient();
        var sdk = NewSdk(client);

        await sdk.MethodSignature.ListSignatureWidgetsAsync();
        await sdk.MethodSignature.ListSignatureWidgetsAsync(new());
        await sdk.MethodSignature.ListSignatureWidgetsAsync(new() { Shade = null, Limit = null, Since = null, Count = null, AsOf = null, Label = null });

        var defaults = QueryPairs(client.Requests[0].Uri);
        Assert.Equal(6, defaults.Length);
        Assert.Contains("shade=blue", defaults);
        Assert.Contains("limit=10", defaults);
        Assert.Contains("count=7", defaults);
        Assert.Contains("asOf=2024-01-02", defaults);
        Assert.Contains("label=plain", defaults);
        Assert.Contains(defaults, p => p.StartsWith("since=2024-01-02T03%3A04%3A05", StringComparison.Ordinal));
        Assert.Equal(defaults, QueryPairs(client.Requests[1].Uri));
        Assert.Equal(defaults, QueryPairs(client.Requests[2].Uri));

        client.Requests.Clear();
        await sdk.MethodSignature.ListSignatureWidgetsAsync(new()
        {
            Shade = "red",
            Limit = 1,
            Since = new DateTime(2025, 6, 7, 8, 9, 10, DateTimeKind.Utc),
            Count = 2,
            AsOf = new LocalDate(2024, 5, 6),
            Label = "fancy",
        });

        var values = QueryPairs(Assert.Single(client.Requests).Uri);
        Assert.Contains("shade=red", values);
        Assert.Contains("limit=1", values);
        Assert.Contains("count=2", values);
        Assert.Contains("asOf=2024-05-06", values);
        Assert.Contains("label=fancy", values);
        Assert.Contains(values, p => p.StartsWith("since=2025-06-07T08%3A09%3A10", StringComparison.Ordinal));
    }

    [Fact]
    public async Task RequiredSecurityPositionalSendsHeader()
    {
        var client = new RecordingHttpClient(_ => null);
        var sdk = NewSdk(client);

        var res = await sdk.MethodSignature.GetSignatureSecuredRequiredAsync(new GetSignatureSecuredRequiredSecurity { SignatureApiKey = "required-key" });

        Assert.Equal(new[] { "required-key" }, Assert.Single(client.Requests).Header(SignatureHeader));
        Assert.Equal(new[] { "required-key" }, res.HttpMeta.Response.Headers.GetValues(SignatureHeader));
    }

    [Fact]
    public async Task OptionalSecurityFromOptions()
    {
        var client = new RecordingHttpClient(_ => null);
        var sdk = NewSdk(client);

        await sdk.MethodSignature.GetSignatureSecuredOptionalAsync();
        await sdk.MethodSignature.GetSignatureSecuredOptionalAsync(new() { Security = new GetSignatureSecuredOptionalSecurity { SignatureApiKey = "optional-key" } });

        Assert.Null(client.Requests[0].Header(SignatureHeader));
        Assert.Equal(new[] { "optional-key" }, client.Requests[1].Header(SignatureHeader));
    }

    [Fact]
    public async Task NextPageCarriesRequestSecurityServerAndToken()
    {
        using var cts = new CancellationTokenSource();
        var client = new RecordingHttpClient(_ => null);
        var sdk = NewSdk(client);

        var first = await sdk.MethodSignature.PaginateSignatureBodyAsync(
            new PaginateSignatureBodySecurity { SignatureApiKey = "page-key" },
            new() { Body = new LimitOffsetConfig { Limit = 5, Offset = 0 }, ServerUrl = LoopbackServerUrl },
            cancellationToken: cts.Token
        );
        Assert.NotNull(first.Next);
        var second = await first.Next!();
        Assert.NotNull(second);

        Assert.Equal(2, client.Requests.Count);
        var page2 = client.Requests[1];
        Assert.Contains("\"offset\":5", page2.Body);
        Assert.Equal(new[] { "page-key" }, page2.Header(SignatureHeader));
        Assert.Equal("127.0.0.1", page2.Uri.Host);
        Assert.Equal(cts.Token, page2.CancellationToken);

        client.Requests.Clear();
        var urlFirst = await sdk.Pagination.PaginationURLParamsAsync(3, cancellationToken: cts.Token);
        Assert.NotNull(urlFirst.Next);
        await urlFirst.Next!();
        Assert.Equal(2, client.Requests.Count);
        Assert.Equal(urlFirst.Res!.Next, client.Requests[1].Uri.ToString());
        Assert.Equal(cts.Token, client.Requests[1].CancellationToken);

        client.Requests.Clear();
        var cursorFirst = await sdk.Pagination.PaginationCursorParamsAsync(0, cancellationToken: cts.Token);
        Assert.NotNull(cursorFirst.Next);
        await cursorFirst.Next!();
        Assert.Equal(2, client.Requests.Count);
        Assert.Contains("cursor=15", QueryPairs(client.Requests[1].Uri));
        Assert.Equal(cts.Token, client.Requests[1].CancellationToken);
    }

    [Fact]
    public async Task StreamingCallForwardsCallerToken()
    {
        using var cts = new CancellationTokenSource();
        var client = new RecordingHttpClient(_ =>
        {
            var response = new HttpResponseMessage(HttpStatusCode.OK)
            {
                Content = new StringContent("data: one\n\ndata: two\n\ndata: three\n\ndata: [SENTINEL]\n\n", Encoding.UTF8),
            };
            response.Content.Headers.ContentType = new System.Net.Http.Headers.MediaTypeHeaderValue("text/event-stream");
            return response;
        });
        var sdk = NewSdk(client);

        var res = await sdk.MethodSignature.SignatureStayOpenAsync(new() { Label = "l" }, cts.Token);

        var events = new List<string>();
        await foreach (var e in res.TextEvent!)
        {
            events.Add(e.Data);
        }
        Assert.Equal(new[] { "one", "two", "three" }, events);
        Assert.Equal(cts.Token, Assert.Single(client.Requests).CancellationToken);
    }

    [Fact]
    public async Task UnionBodyMemberOverloadsForwardThroughFactory()
    {
        var client = new RecordingHttpClient();
        var sdk = NewSdk(client);
        var widget = new SignatureWidget { Shared = "u" };

        await sdk.MethodSignature.SendSignatureUnionAsync(widget);
        await sdk.MethodSignature.SendSignatureUnionAsync(SendSignatureUnionRequestBody.CreateSignatureWidget(widget));
        await sdk.MethodSignature.SendSignatureUnionAsync("text");
        await sdk.MethodSignature.SendSignatureUnionAsync(SendSignatureUnionRequestBody.CreateStr("text"));
        Assert.Equal(new string?[] { "{\"shared\":\"u\"}", "{\"shared\":\"u\"}", "\"text\"", "\"text\"" }, Bodies(client));

        client.Requests.Clear();
        var overloadParamName = typeof(MethodSignature).GetMethods()
            .Single(m => m.Name == nameof(MethodSignature.SendSignatureUnionAsync) && m.GetParameters()[0].ParameterType == typeof(SignatureWidget))
            .GetParameters()[0].Name;
        var ex = await Assert.ThrowsAsync<ArgumentNullException>(() => sdk.MethodSignature.SendSignatureUnionAsync((SignatureWidget)null!));
        Assert.Equal(overloadParamName, ex.ParamName);
        Assert.Empty(client.Requests);

        await sdk.MethodSignature.SendSignatureUnionOptionalAsync(new() { Body = widget });
        await sdk.MethodSignature.SendSignatureUnionOptionalAsync(new() { Body = "text" });
        Assert.Equal(new string?[] { "{\"shared\":\"u\"}", "\"text\"" }, Bodies(client));
    }

    [Fact]
    public void NoPublicRequestObjectMethod()
    {
        var requestsNamespace = typeof(UpdateSignatureWidgetOptions).Namespace;
        var methodCount = 0;

        foreach (var sdkClass in SdkClasses())
        {
            var groups = sdkClass.GetMethods(BindingFlags.Public | BindingFlags.Instance | BindingFlags.DeclaredOnly)
                .Where(m => m.Name.EndsWith("Async", StringComparison.Ordinal))
                .GroupBy(m => m.Name);

            foreach (var group in groups)
            {
                var methods = group.ToList();
                var operation = group.Key.Substring(0, group.Key.Length - "Async".Length);
                foreach (var method in methods)
                {
                    methodCount++;
                    var parameters = method.GetParameters();
                    Assert.True(parameters.Length >= 2, $"{sdkClass.Name}.{method.Name}");
                    Assert.Equal(typeof(CancellationToken), parameters[^1].ParameterType);
                    var optionsType = parameters[^2].ParameterType;
                    Assert.Equal("options", parameters[^2].Name);
                    Assert.Equal(requestsNamespace, optionsType.Namespace);
                    Assert.EndsWith("Options", optionsType.Name);
                    Assert.Equal(methods[0].GetParameters()[^2].ParameterType, optionsType);
                    var requestTypeName = optionsType.Name.Substring(0, optionsType.Name.Length - "Options".Length) + "Request";
                    Assert.DoesNotContain(parameters, p => p.ParameterType.Name == requestTypeName && p.ParameterType.Namespace == requestsNamespace);
                }

                if (methods.Count == 1)
                {
                    continue;
                }

                var slot = Enumerable.Range(0, methods[0].GetParameters().Length)
                    .Single(i => methods.Select(m => m.GetParameters()[i].ParameterType).Distinct().Count() > 1);
                Assert.All(methods, m => Assert.Equal(methods[0].GetParameters().Length, m.GetParameters().Length));
                Assert.All(methods, m => Assert.All(
                    m.GetParameters().Select((p, i) => (p, i)).Where(x => x.i != slot),
                    x => Assert.Equal(methods[0].GetParameters()[x.i].ParameterType, x.p.ParameterType)
                ));

                var main = methods.Where(m => methods.All(other => other == m || IsUnionMember(m.GetParameters()[slot].ParameterType, other.GetParameters()[slot].ParameterType))).ToList();
                Assert.True(main.Count == 1, $"{sdkClass.Name}.{group.Key}: expected one main method among {methods.Count}");
                Assert.Equal("body", main[0].GetParameters()[slot].Name);
            }
        }

        Assert.True(methodCount > 200, $"only {methodCount} public methods found");
    }

    [Fact]
    public async Task PositionalParametersFollowSpecOrder()
    {
        Assert.Equal(new[] { "id", "mode", "body", "options", "cancellationToken" }, ParameterNames(nameof(MethodSignature.PutSignatureOrderBodyLastAsync)));
        Assert.Equal(new[] { "mode", "id", "options", "cancellationToken" }, ParameterNames(nameof(MethodSignature.GetSignatureOrderQueryFirstAsync)));
        Assert.Equal(new[] { "zeta", "beta", "xSignatureMiddle", "alpha", "options", "cancellationToken" }, ParameterNames(nameof(MethodSignature.GetSignatureOrderMixedAsync)));
        Assert.Equal(new[] { "id", "mode", "revision", "options", "cancellationToken" }, ParameterNames(nameof(MethodSignature.UpdateSignatureWidgetAsync)));

        var client = new RecordingHttpClient();
        var sdk = NewSdk(client);

        await sdk.MethodSignature.PutSignatureOrderBodyLastAsync("id-1", "mode-1", new SignatureWidget { Shared = "body-1" });
        await sdk.MethodSignature.GetSignatureOrderQueryFirstAsync("mode-2", "id-2");
        await sdk.MethodSignature.GetSignatureOrderMixedAsync("z", "b", "middle", "a");
        await sdk.MethodSignature.UpdateSignatureWidgetAsync("id-4", "mode-4", "rev-4");

        Assert.Equal("/signature/order-body/id-1", client.Requests[0].Uri.AbsolutePath);
        Assert.Equal(new[] { "mode=mode-1" }, QueryPairs(client.Requests[0].Uri));
        Assert.Equal("{\"shared\":\"body-1\"}", client.Requests[0].Body);

        Assert.Equal("/signature/order-query/id-2", client.Requests[1].Uri.AbsolutePath);
        Assert.Equal(new[] { "mode=mode-2" }, QueryPairs(client.Requests[1].Uri));

        Assert.Equal("/signature/order-mixed", client.Requests[2].Uri.AbsolutePath);
        Assert.Equal(new[] { "alpha=a", "beta=b", "zeta=z" }, QueryPairs(client.Requests[2].Uri).OrderBy(p => p, StringComparer.Ordinal));
        Assert.Equal(new[] { "middle" }, client.Requests[2].Header("x-signature-middle"));

        Assert.Equal("/signature/widgets/id-4", client.Requests[3].Uri.AbsolutePath);
        Assert.Equal(new[] { "mode=mode-4", "revision=rev-4" }, QueryPairs(client.Requests[3].Uri));
    }

    [Fact]
    public async Task RequiredEmptyObjectBodiesSerializeEmptyObjects()
    {
        var client = new RecordingHttpClient();
        var sdk = NewSdk(client);

        await Record.ExceptionAsync(() => sdk.RequestBodies.RequestBodyPostEmptyObjectAsync(new RequestBodyPostEmptyObjectRequestBody()));
        await Record.ExceptionAsync(() => sdk.RequestBodies.NullableRequiredEmptyObjectPostAsync(new NullableRequiredEmptyObjectPostRequestBody { }));

        Assert.Equal(new string?[] { "{}", "{\"NullableRequiredObj\":null,\"RequiredObj\":{}}" }, Bodies(client));
    }

    [Fact]
    public void UnionBodyMemberOverloadsAreVisible()
    {
        foreach (var type in new[] { typeof(MethodSignature), typeof(IMethodSignature) })
        {
            var overloads = type.GetMethods()
                .Where(m => m.Name == nameof(IMethodSignature.SendSignatureUnionAsync))
                .ToDictionary(m => m.GetParameters()[0].ParameterType);

            Assert.Equal(3, overloads.Count);
            Assert.Equal(
                new[] { typeof(SendSignatureUnionRequestBody), typeof(SignatureWidget), typeof(string) }.OrderBy(t => t.FullName),
                overloads.Keys.OrderBy(t => t.FullName)
            );
            Assert.Equal(new[] { "body", "options", "cancellationToken" }, overloads[typeof(SendSignatureUnionRequestBody)].GetParameters().Select(p => p.Name));
            Assert.Equal(new[] { "signatureWidget", "options", "cancellationToken" }, overloads[typeof(SignatureWidget)].GetParameters().Select(p => p.Name));
            Assert.Equal(new[] { "str", "options", "cancellationToken" }, overloads[typeof(string)].GetParameters().Select(p => p.Name));
            Assert.All(overloads.Values, m => Assert.Equal(typeof(SendSignatureUnionOptions), m.GetParameters()[1].ParameterType));

            Assert.Single(type.GetMethods(), m => m.Name == nameof(IMethodSignature.SendSignatureUnionOptionalAsync));
        }

        var sdk = NewSdk(new RecordingHttpClient());
        Func<SignatureWidget, SendSignatureUnionOptions?, CancellationToken, Task<SendSignatureUnionResponse>> send = sdk.MethodSignature.SendSignatureUnionAsync;
        Assert.NotNull(send);
    }

    private const string SignatureHeader = "x-inject-header-signature";

    private static readonly string LoopbackServerUrl = $"http://127.0.0.1:{CommonHelpers.ApiTestServicePort}";

    private static SDK NewSdk(
        RecordingHttpClient client,
        string? globalQueryParam = null,
        string? signatureLabel = null,
        long? signatureCount = null,
        SignatureShade? signatureShade = null
    ) => new SDK(
        client: client,
        globalQueryParam: globalQueryParam,
        signatureLabel: signatureLabel,
        signatureCount: signatureCount,
        signatureShade: signatureShade,
        security: new Security()
        {
            ClientCredentials = new SchemeClientCredentials()
            {
                ClientID = "speakeasy-sdks",
                ClientSecret = $"supersecret-{CommonHelpers.RandSeq(10)}",
                Audience = "",
            }
        }
    );

    private static string[] QueryPairs(Uri uri) =>
        uri.Query.TrimStart('?').Split('&', StringSplitOptions.RemoveEmptyEntries);

    private static string?[] Bodies(RecordingHttpClient client) => client.Requests.Select(r => r.Body).ToArray();

    private static string?[] ParameterNames(string methodName) =>
        typeof(MethodSignature).GetMethods().Single(m => m.Name == methodName).GetParameters().Select(p => p.Name).ToArray();

    private static bool IsUnionMember(System.Type union, System.Type member) =>
        union.GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Any(m => m.Name.StartsWith("Create", StringComparison.Ordinal)
                && m.ReturnType == union
                && m.GetParameters().Length == 1
                && m.GetParameters()[0].ParameterType == member);

    private static IEnumerable<System.Type> SdkClasses()
    {
        var assembly = typeof(SDK).Assembly;
        var sdkNamespace = typeof(SDK).Namespace;
        var interfaces = new HashSet<System.Type>(
            assembly.GetTypes().Where(t => t.IsInterface && t.Namespace == sdkNamespace && t.GetProperty("SDKConfiguration") == null)
        );
        return assembly.GetTypes().Where(t =>
            t.IsClass && t.IsPublic && t.Namespace == sdkNamespace
            && t.GetProperty("SDKConfiguration") != null
            && (t == typeof(SDK) || t.GetInterfaces().Any(interfaces.Contains)));
    }

    private sealed class RecordedRequest
    {
        public HttpMethod Method { get; init; } = HttpMethod.Get;
        public Uri Uri { get; init; } = default!;
        public Dictionary<string, string[]> Headers { get; init; } = new(StringComparer.OrdinalIgnoreCase);
        public string? Body { get; init; }
        public CancellationToken CancellationToken { get; init; }

        public string[]? Header(string name) => Headers.TryGetValue(name, out var values) ? values : null;
    }

    private sealed class RecordingHttpClient : ISDKHttpClient
    {
        private readonly SDKHttpClient inner = new SDKHttpClient();
        private readonly Func<HttpRequestMessage, HttpResponseMessage?> respond;

        public RecordingHttpClient(Func<HttpRequestMessage, HttpResponseMessage?>? respond = null)
        {
            this.respond = respond ?? (_ => new HttpResponseMessage(HttpStatusCode.OK));
        }

        public List<RecordedRequest> Requests { get; } = new List<RecordedRequest>();

        public async Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken = default)
        {
            var headers = new Dictionary<string, string[]>(StringComparer.OrdinalIgnoreCase);
            foreach (var header in request.Headers)
            {
                headers[header.Key] = header.Value.ToArray();
            }

            var isTokenRequest = request.RequestUri!.AbsolutePath.Contains("/clientcredentials/token");
            if (!isTokenRequest)
            {
                Requests.Add(new RecordedRequest
                {
                    Method = request.Method,
                    Uri = request.RequestUri,
                    Headers = headers,
                    Body = request.Content == null ? null : await request.Content.ReadAsStringAsync(cancellationToken),
                    CancellationToken = cancellationToken,
                });
            }

            var response = isTokenRequest ? null : respond(request);
            return response ?? await inner.SendAsync(request, cancellationToken);
        }

        public Task<HttpRequestMessage> CloneAsync(HttpRequestMessage request) => inner.CloneAsync(request);
    }
}
