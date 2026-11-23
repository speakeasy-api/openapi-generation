#nullable enable
using Openapi;
using Openapi.Hooks;
using Openapi.Utils;
using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using Xunit;

public class SDKConfigurationShould
{
    private sealed class WrappingClient : DefaultHttpClient
    {
        public WrappingClient(IDefaultHttpClient inner)
        {
            Inner = inner;
        }

        public IDefaultHttpClient Inner { get; }
    }

    private sealed class DelegateInitHook : ISDKInitHook
    {
        private readonly Func<SDKConfig, SDKConfig> _body;

        public DelegateInitHook(Func<SDKConfig, SDKConfig> body)
        {
            _body = body;
        }

        public List<SDKConfig> Received { get; } = new List<SDKConfig>();

        public SDKConfig SDKInit(SDKConfig config)
        {
            Received.Add(config);
            return _body(config);
        }
    }

    [Fact]
    public void RunInitHooksOnACopyOfTheCallersConfig()
    {
        var config = new SDKConfig { ServerIndex = 2 };
        var callerClient = config.Client;
        var callerUserAgent = config.UserAgent;
        var hook = new DelegateInitHook(c =>
        {
            c.ServerVariables[2]["hostname"] = "edited-by-hook.example.com";
            c.UserAgent = "hook-agent";
            return c;
        });
        config.Hooks.RegisterSDKInitHook(hook);

        var sdk = new SDK(config);

        Assert.NotSame(config, Assert.Single(hook.Received));
        Assert.Same(callerClient, config.Client);
        Assert.Equal("localhost", config.ServerVariables[2]["hostname"]);
        Assert.Equal(callerUserAgent, config.UserAgent);
        Assert.Equal("edited-by-hook.example.com", sdk.SDKConfiguration.ServerVariables[2]["hostname"]);
        Assert.Equal("hook-agent", sdk.SDKConfiguration.UserAgent);
        Assert.IsType<TestClient>(sdk.SDKConfiguration.Client);
    }

    [Fact]
    public void WrapTheCallersClientOncePerSDK()
    {
        var config = new SDKConfig();
        var callerClient = config.Client;
        config.Hooks.RegisterSDKInitHook(
            new DelegateInitHook(c =>
            {
                c.Client = new WrappingClient(c.Client);
                return c;
            })
        );

        var first = new SDK(config);
        var second = new SDK(config);

        foreach (var sdk in new[] { first, second })
        {
            var wrapper = Assert.IsType<WrappingClient>(sdk.SDKConfiguration.Client);
            Assert.IsType<TestClient>(wrapper.Inner);
        }
        Assert.NotSame(first.SDKConfiguration.Client, second.SDKConfiguration.Client);
        Assert.Same(callerClient, config.Client);
    }

    [Fact]
    public void IgnoreCallerEditsAfterConstruction()
    {
        var config = new SDKConfig { ServerIndex = 2 };
        config.SetServerVariable("hostname", "before.example.com");
        var sdk = new SDK(config);
        var url = sdk.SDKConfiguration.GetTemplatedServerUrl();

        config.SetServerVariable("hostname", "after.example.com");
        config.ServerVariables[2]["port"] = "1";
        config.ServerUrl = "http://after.example.com";
        config.ServerIndex = 0;

        Assert.StartsWith("http://before.example.com:", url);
        Assert.Equal(url, sdk.SDKConfiguration.GetTemplatedServerUrl());
        Assert.Equal(2, sdk.SDKConfiguration.ServerIndex);
        Assert.Equal("", sdk.SDKConfiguration.ServerUrl);
    }

    [Fact]
    public void IgnoreEditsAnInitHookMakesAfterConstruction()
    {
        SDKConfig? kept = null;
        var config = new SDKConfig { ServerIndex = 2 };
        config.Hooks.RegisterSDKInitHook(
            new DelegateInitHook(c =>
            {
                kept = c;
                return c;
            })
        );
        var sdk = new SDK(config);
        var url = sdk.SDKConfiguration.GetTemplatedServerUrl();

        Assert.NotNull(kept);
        kept!.ServerUrl = "http://kept.example.com";
        kept.SetServerVariable("hostname", "kept.example.com");

        Assert.Equal(url, sdk.SDKConfiguration.GetTemplatedServerUrl());
    }

    [Fact]
    public void GiveEachBuiltSDKItsOwnConfigurationAndHooks()
    {
        var builder = SDK.Builder().WithServerIndex(2).WithHostname("a.example.com");

        var first = builder.Build();
        var second = builder.WithHostname("b.example.com").Build();

        Assert.StartsWith("http://a.example.com:", first.SDKConfiguration.GetTemplatedServerUrl());
        Assert.StartsWith("http://b.example.com:", second.SDKConfiguration.GetTemplatedServerUrl());
        Assert.NotSame(first.SDKConfiguration.Hooks, second.SDKConfiguration.Hooks);
        Assert.NotSame(first.SDKConfiguration.Client, second.SDKConfiguration.Client);
    }

    [Fact]
    public void RejectANullConfig()
    {
        var ex = Assert.Throws<ArgumentNullException>(() => new SDK(null!));

        Assert.Equal("config", ex.ParamName);
    }

    [Theory]
    [InlineData(true, "mutate")]
    [InlineData(true, "replace")]
    [InlineData(false, "mutate")]
    [InlineData(false, "replace")]
    [InlineData(false, "none")]
    public void RejectANullResultFromAnyInitHook(bool nullHookFirst, string laterHookKind)
    {
        var config = new SDKConfig();
        var nullHook = new DelegateInitHook(_ => null!);
        var laterHook = new DelegateInitHook(c =>
        {
            if (laterHookKind == "replace")
            {
                return new SDKConfig();
            }
            c.UserAgent = "later";
            return c;
        });
        if (nullHookFirst)
        {
            config.Hooks.sdkInitHooks.Insert(0, nullHook);
        }
        else
        {
            config.Hooks.RegisterSDKInitHook(nullHook);
        }
        if (laterHookKind != "none")
        {
            config.Hooks.RegisterSDKInitHook(laterHook);
        }

        Assert.Throws<InvalidOperationException>(() => new SDK(config));
        Assert.Single(nullHook.Received);
        Assert.Empty(laterHook.Received);
    }

    [Fact]
    public void ShareTheSnapshotWithSubSDKsAndHookContexts()
    {
        var sdk = new SDK();

        var servers = new Servers(sdk.SDKConfiguration);
        var hookCtx = new HookContext(sdk.SDKConfiguration, "http://localhost", "operation", null, null);

        Assert.Same(sdk.SDKConfiguration, servers.SDKConfiguration);
        Assert.Same(sdk.SDKConfiguration, hookCtx.SDKConfiguration);
    }

    [Fact]
    public void ExposeReadOnlyServerVariables()
    {
        var sdk = new SDK(serverIndex: 2, hostname: "localhost");
        var variables = sdk.SDKConfiguration.ServerVariables;

        Assert.Throws<NotSupportedException>(
            () => ((IDictionary<string, string>)variables[2])["hostname"] = "other.example.com"
        );
        Assert.Throws<NotSupportedException>(
            () => ((ICollection<IReadOnlyDictionary<string, string>>)variables).Clear()
        );
        Assert.Equal("localhost", variables[2]["hostname"]);
    }

    [Fact]
    public void ExposeEverySDKConfigPropertyWithoutASetter()
    {
        var snapshot = typeof(SDKConfiguration)
            .GetProperties(BindingFlags.Public | BindingFlags.Instance)
            .ToDictionary(p => p.Name);
        var options = typeof(SDKConfig).GetProperties(BindingFlags.Public | BindingFlags.Instance);

        Assert.Empty(typeof(SDKConfiguration).GetConstructors());
        Assert.All(snapshot.Values, p => Assert.Null(p.SetMethod));
        Assert.Equal(options.Select(p => p.Name).OrderBy(n => n), snapshot.Keys.OrderBy(n => n));
        Assert.All(
            options.Where(p => p.Name != nameof(SDKConfig.ServerVariables)),
            p => Assert.Equal(p.PropertyType, snapshot[p.Name].PropertyType)
        );
    }
}
