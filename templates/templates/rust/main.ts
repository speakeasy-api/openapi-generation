require("includes/includes.ts");

// @ts-ignore
function runJobs(jobs: Job[]) {
  for (const job of jobs) {
    if (!handleCommonJobs(job)) {
      throw new Error(`Unknown job ID: ${job.ID}`);
    }
  }
}

// @ts-ignore
function getJobs(): Job[] {
  const sdk = context.Global.AST.MainSDK;
  const typeName = rustSDKTypeName(sdk, true);
  const description = (
    sdk.Comments?.Summary ||
    sdk.Comments?.Description ||
    ""
  ).trim();
  const hasSecurity = (sdk.Security?.Type?.Fields ?? []).length > 0;
  const securityType = hasSecurity ? rustType(sdk.Security.Type) : "";

  templateFile("types.rs.stmpl", "src/types.rs", {});
  templateFile("utils.rs.stmpl", "src/utils.rs", {});
  templateFile("retries.rs.stmpl", "src/retries.rs", {});

  const globals = getRustGlobals(sdk);
  const hasHookRegistration = accountHasFeatureAccess("sdkHooks");
  templateFile("hooks.rs.stmpl", "src/hooks.rs", {
    HasGlobals: globals.length > 0,
    HasHookRegistration: hasHookRegistration,
  });
  if (hasHookRegistration && !readFile("src/hooks/registration.rs")) {
    templateFile(
      "hooks_registration.rs.stmpl",
      "src/hooks/registration.rs",
      {},
    );
  }

  const groups = getRustFeatureGroups(sdk);
  const features = groups.map((group) => group.Feature).filter(Boolean);
  const applySecurity = hasSecurity
    ? templateRustSecurity(sdk.Security, "        ", true)
    : "";
  const securityEnv = hasSecurity ? templateRustSecurityEnv(sdk.Security) : "";
  const impl = templateRustSDKImpl(
    sdk,
    typeName,
    [
      `    /// Starts configuring a client.\n    pub fn builder() -> ${typeName}Builder {\n        ${typeName}Builder::default()\n    }\n`,
    ],
    groups,
  );

  const hasStreams = [impl, ...groups.map((group) => group.Content)].some(
    (code) => code.includes("crate::stream::"),
  );
  templateFile("lib.rs.stmpl", "src/lib.rs", {
    Docs:
      rustDocComment(sdk.Comments, "").replace(/^\/\/\//gm, "//!") ||
      `//! A client for the ${typeName} API.\n`,
    HasStreams: hasStreams,
  });
  if (hasStreams) {
    templateFile("stream.rs.stmpl", "src/stream.rs", {});
  }

  const models = collectRustModels();
  const gates = computeRustModelGates(
    groups,
    [
      impl,
      securityType,
      applySecurity,
      securityEnv,
      ...globals.map((global) => global.Type),
    ].join("\n"),
    models,
  );
  const modules = groupRustModels(models, gates);
  const moduleNames = Array.from(modules.keys()).sort();
  templateFile("models.rs.stmpl", "src/models.rs", { Modules: moduleNames });
  for (const moduleName of moduleNames) {
    templateFile("models.rs.stmpl", `src/models/${moduleName}.rs`, {
      Content: modules.get(moduleName).join("\n"),
    });
  }

  templateFile("Cargo.toml.stmpl", "Cargo.toml", {
    Description: description
      ? JSON.stringify(description.split(/\r?\n/)[0])
          .replace(/\$/g, "\\u0024")
          .replace(/\u007f/g, "\\u007f")
      : "",
    Features: features,
    Versions: cargoDependencyVersions(),
  });

  templateFile("sdk.rs.stmpl", "src/sdk.rs", {
    HasHookRegistration: hasHookRegistration,
    DefaultServerURL: rustStringLiteral(rustDefaultServerURL(sdk.Servers)),
    HasSecurity: hasSecurity,
    SecurityType: securityType,
    ApplySecurity: applySecurity,
    SecurityEnv: securityEnv,
    HasGlobals: globals.length > 0,
    Globals: globals,
    HasPagination: hasRustPagination(sdk),
    SDKVersion: rustStringLiteral(`${context.Global.Config.SDKVersion ?? ""}`),
    GenVersion: rustStringLiteral(`${context.Global.Config.GenVersion ?? ""}`),
    DocVersion: rustStringLiteral(`${context.Global.Config.DocVersion ?? ""}`),
    UserAgent: rustStringLiteral(
      `speakeasy-sdk/rust ${context.Global.Config.SDKVersion} ${context.Global.Config.GenVersion} ${context.Global.Config.DocVersion} ${context.Global.Config.PackageName}`.replace(
        /[^\x20-\x7e]/g,
        "",
      ),
    ),
    Docs: rustDocComment(sdk.Comments, ""),
    TypeName: typeName,
    Impl: impl,
    Groups: groups.map((group) => ({
      Module: group.Module,
      Gate: group.Feature ? rustCfgAttribute([group.Feature]) : "",
    })),
  });
  for (const group of groups) {
    templateFile("sdk_group.rs.stmpl", `src/sdk/${group.Module}.rs`, {
      Content: group.Content,
    });
  }

  templateFile("errors.rs.stmpl", "src/errors.rs", {
    ErrorTypes: getRustErrorTypes().map((error) => ({
      ...error,
      Gate: gates.get(error.Type) ?? "",
    })),
  });

  templateFile("README.md.stmpl", "README.md", {
    HasHookRegistration: hasHookRegistration,
    Description: description,
    CrateIdent: `${context.Global.Config.PackageName}`.replace(/-/g, "_"),
    TypeName: typeName,
    HasSecurity: hasSecurity,
    HasPagination: hasRustPagination(sdk),
    HasStreams: hasStreams,
    Features: features,
    EnvVars: [
      ...(securityEnv.match(/std::env::var\("[^"]+"\)/g) ?? []),
      ...globals.map((global) => `(${global.EnvVar})`),
    ]
      .map((code) => code.match(/\("([^"]+)"\)/)?.[1])
      .filter(Boolean),
  });

  if (context.Global.AST.MainSDK.OutputTests) {
    templateDirectory(`tests/common`, `tests`);

    const groupTestPath = `tests/${context.Global.AST.MainSDK.TestGroup}`;
    if (directoryExists(groupTestPath)) {
      templateDirectory(groupTestPath, `tests`);
    }
  }

  templateGitignore();

  return getGeneratedLicenseJobs();
}
