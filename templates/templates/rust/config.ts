/** Returns the structured dependency list for this template.
 * This is the single source of truth for all dependencies.
 * Used by both template rendering and security scanning. */
// @ts-ignore
function getTemplateDependencies() {
  return {
    base64: {
      name: "base64",
      version: "0.22.1",
      cpe: "cpe:2.3:a:marshallpierce:base64:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
    bytes: {
      name: "bytes",
      version: "1.11.1",
      cpe: "cpe:2.3:a:tokio:bytes:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
    chrono: {
      name: "chrono",
      version: "0.4.42",
      cpe: "cpe:2.3:a:chronotope:chrono:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
    "futures-core": {
      name: "futures-core",
      version: "0.3.32",
      cpe: "cpe:2.3:a:rust-lang:futures:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
    httpdate: {
      name: "httpdate",
      version: "1.0.3",
      cpe: "cpe:2.3:a:pyfisch:httpdate:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
    jiff: {
      name: "jiff",
      version: "0.2.15",
      cpe: "cpe:2.3:a:burntsushi:jiff:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
    reqwest: {
      name: "reqwest",
      version: "0.13.5",
      cpe: "cpe:2.3:a:seanmonstar:reqwest:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
    rust_decimal: {
      name: "rust_decimal",
      version: "1.39.0",
      cpe: "cpe:2.3:a:paupino:rust_decimal:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
    serde: {
      name: "serde",
      version: "1.0.229",
      cpe: "cpe:2.3:a:serde-rs:serde:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
    serde_json: {
      name: "serde_json",
      version: "1.0.157",
      cpe: "cpe:2.3:a:serde-rs:serde_json:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
    time: {
      name: "time",
      version: "0.3.47",
      cpe: "cpe:2.3:a:time-rs:time:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
    tokio: {
      name: "tokio",
      version: "1.54.1",
      cpe: "cpe:2.3:a:tokio:tokio:*:*:*:*:*:rust:*:*",
      ecosystem: "crates.io",
      category: "runtime",
    },
  };
}

// @ts-ignore
function upgradeConfig(oldVersion, newVersion, cfg, defaults) {
  return cfg;
}

// @ts-ignore
function getConfigFields(
  commonFields: SDKGenConfigFields,
  newSDK: boolean,
): SDKGenConfigFields {
  return {
    ...commonFields,
    packageName: {
      Name: "packageName",
      Required: true,
      DefaultValue: "openapi",
      Description:
        "The name of the generated crate, as published to crates.io and used in Cargo.toml.",
      ValidationRegex: /^[a-zA-Z][a-zA-Z0-9_-]*$/.source,
      ValidationMessage:
        "Letters, numbers, hyphens or underscores only. Must start with a letter.",
      ValidationExamples: {
        valid: ["acme", "acme-api", "acme_api"],
        invalid: ["", "acme api", "1acme", "-acme"],
      },
    },
    envVarPrefix: {
      Name: "envVarPrefix",
      Required: false,
      Description:
        "The environment variable prefix for security overrides. If empty, credentials are never read from the environment.",
    },
    imports: {
      Name: "imports",
      Required: false,
      DefaultValue: {
        option: "openapi",
        paths: {
          shared: "shared",
          operations: "operations",
          errors: "errors",
          callbacks: "callbacks",
          webhooks: "webhooks",
        },
      },
      Description: "Configuration for model import structure",
    },
  };
}

// @ts-ignore
function getGeneratorConfig(
  _genConfig: GeneratorInitialConfiguration,
): TargetInitialConfiguration {
  const cargo: RunnerCommandDependency = {
    command: "cargo",
    version: {
      args: ["--version"],
      regex: `(?m)cargo (\\d+\\.\\d+\\.\\d+).*?`,
      minVersion: "1.88.0",
    },
    installDocumentation: `Install Rust by following the instructions at https://www.rust-lang.org/tools/install.`,
  };
  const result: TargetInitialConfiguration = {
    compile: {
      runner: {
        commands: [
          { command: "cargo", args: ["fmt"], ignoreFailure: true },
          { command: "cargo", args: ["check", "--all-targets"] },
        ],
        dependencies: { commands: [cargo] },
      },
    },
    testing: {
      runner: {
        commands: [{ command: "cargo", args: ["test"] }],
        dependencies: { commands: [cargo] },
      },
    },
  };

  return result;
}
