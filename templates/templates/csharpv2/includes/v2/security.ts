// @ts-ignore
function templateApplyOpSecurity(op: Operation): string {
  const typeName = sanitizeClassName(op.Security.Type.Name);
  const ns = getModelNamespace(op.Security.Type.OutputLocation, true);
  return `global::${ns}.${typeName}Applier.Apply(() => security, httpRequest)`;
}

unregisterTemplateFunc("templateApplyOpSecurity");
registerTemplateFunc("templateApplyOpSecurity", templateApplyOpSecurity);

// @ts-ignore
function templateApplyGlobalSecurity(op: Operation): string {
  const secType = context.Global.AST.MainSDK.Security.Type;
  const typeName = sanitizeClassName(secType.Name);
  const ns = getModelNamespace(secType.OutputLocation, true);

  const hoisted = op.HoistedSecurityConfig;
  const allowedArg =
    hoisted && !hoisted.Equivalent
      ? `, new global::System.Collections.Generic.List<string> { ${hoisted.Fields.map(
          (f) => `"${sanitizeOwnedFieldName(f.Name, secType)}"`,
        ).join(", ")} }`
      : "";

  return `if (SDKConfiguration.SecuritySource != null)
            {
                httpRequest = global::${ns}.${typeName}Applier.Apply(SDKConfiguration.SecuritySource, httpRequest${allowedArg});
            }`;
}

unregisterTemplateFunc("templateApplyGlobalSecurity");
registerTemplateFunc(
  "templateApplyGlobalSecurity",
  templateApplyGlobalSecurity,
);

// @ts-ignore
function getHTTPMetadata(): string {
  // SDKs without component models have no shared-model namespace import.
  return `global::${getScopeNamespace("shared", true)}.HTTPMetadata`;
}

unregisterTemplateFunc("getHTTPMetadata");
registerTemplateFunc("getHTTPMetadata", getHTTPMetadata);
