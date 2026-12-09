const rustReservedSDKTypeNames = new Set([
  "ApiError",
  "Arc",
  "Call",
  "CallOptions",
  "Error",
  "ErrorData",
  "EventStream",
  "Failure",
  "Globals",
  "Hook",
  "HookContext",
  "Hooks",
  "NextPage",
  "Nullable",
  "OperationContext",
  "PageFuture",
  "PageInput",
  "PageState",
  "PageKind",
  "Pager",
  "Paginated",
  "Prepare",
  "PreparedRequest",
  "Read",
  "Response",
  "RetryConfig",
  "SdkConfiguration",
  "SdkInit",
  "SecurityFuture",
  "SecuritySource",
  "TransportError",
]);

function rustSDKTypeName(sdk: SDK, isMain: boolean): string {
  const mainName = sanitizeClassName(
    context.Global.Config.SDKName ||
      context.Global.AST.MainSDK.Type?.Name ||
      "Sdk",
  ).replace(/SDK(?=[A-Z0-9]|$)/g, "Sdk");
  const client = rustReservedSDKTypeNames.has(mainName)
    ? `${mainName}Sdk`
    : mainName;
  if (isMain) return client;

  const name = sanitizeClassName(sdk.Type.Name);
  const group = rustReservedSDKTypeNames.has(name) ? `${name}Sdk` : name;
  return group === client || group === `${client}Builder`
    ? `${group}Sdk`
    : group;
}

function collectRustSubSDKs(sdk: SDK): SDK[] {
  const result: SDK[] = [];

  for (const subSDK of sdk.SubSDKs ?? []) {
    if (!subSDK.Type?.Name) {
      continue;
    }
    result.push(subSDK, ...collectRustSubSDKs(subSDK));
  }

  return result;
}

function templateRustSDKImpl(
  sdk: SDK,
  typeName: string,
  members: string[] = [],
  groups: RustFeatureGroup[] = [],
): string {
  for (const subSDK of sdk.SubSDKs ?? []) {
    if (!subSDK.Type?.Name) {
      continue;
    }
    const subTypeName = rustSDKTypeName(subSDK, false);
    const feature = groups.find((group) => group.FieldName === subSDK.FieldName)
      ?.Feature;
    const gate = feature ? `    ${rustCfgAttribute([feature])}\n` : "";
    members.push(
      `${
        rustDocComment(subSDK.Comments, "    ") ||
        `    /// The \`${subSDK.FieldName}\` operations.\n`
      }${gate}    pub fn ${sanitizeFieldName(
        subSDK.FieldName,
      )}(&self) -> ${subTypeName} {\n        ${subTypeName} {\n            config: self.config.clone(),\n        }\n    }\n`,
    );
  }

  const takenNames = new Set(
    (sdk.Operations ?? []).map((operation) =>
      rustOperationMethodName(operation),
    ),
  );
  for (const operation of sdk.Operations ?? []) {
    const rendered = templateRustOperation(operation, takenNames);
    if (rendered) {
      members.push(rendered);
    }
  }

  if (members.length === 0) {
    return `impl ${typeName} {}\n`;
  }

  return `impl ${typeName} {\n${members.join("\n")}}\n`;
}

function templateRustSubSDK(sdk: SDK): string {
  const typeName = rustSDKTypeName(sdk, false);

  return `${
    rustDocComment(sdk.Comments, "") ||
    `/// The \`${sdk.FieldName}\` operations.\n`
  }#[derive(Debug, Clone)]\npub struct ${typeName} {\n    #[allow(dead_code)]\n    pub(crate) config: Arc<SdkConfiguration>,\n}\n\n${templateRustSDKImpl(
    sdk,
    typeName,
  )}`;
}

type RustGlobal = {
  Name: string;
  Setter: string;
  Type: string;
  ArgType: string;
  ArgConvert: string;
  Docs: string;
  EnvVar: string;
  EnvParse: string;
};

const rustBuilderMethods = new Set([
  "build",
  "client",
  "disable_retries",
  "hook",
  "retry_config",
  "security",
  "security_source",
  "server_url",
]);

function getRustGlobals(sdk: SDK): RustGlobal[] {
  return (sdk.Globals?.Fields ?? []).map((field) => {
    const name = sanitizeFieldName(field.Name);
    const type = rustType(field.Type);
    const stringValue = [
      "String",
      "crate::types::Date",
      "crate::types::DateTime",
      "crate::types::DecimalString",
      "crate::types::Base64Bytes",
    ].includes(type);
    const converts = stringValue || type === "crate::types::Decimal";
    const bare = name.replace(/^r#/, "");

    return {
      Name: name,
      Setter: rustBuilderMethods.has(bare) ? `${bare}_global` : name,
      Type: type,
      ArgType: converts ? `impl Into<${type}>` : type,
      ArgConvert: converts ? ".into()" : "",
      Docs: rustDocComment(field.Comments, "    "),
      EnvVar:
        context.Global.Config.EnvVarPrefix &&
        (converts || ["bool", "i64", "i32", "f64", "f32"].includes(type))
          ? rustStringLiteral(templateGlobalEnvVars(field))
          : "",
      EnvParse: stringValue
        ? type === "String"
          ? "Some(value)"
          : "Some(value.into())"
        : `${field.Type.Type}` === "boolean"
        ? "crate::utils::parse_bool(&value)"
        : "value.trim().parse().ok()",
    };
  });
}
