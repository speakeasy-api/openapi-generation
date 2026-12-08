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
      minVersion: "1.85.0",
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
