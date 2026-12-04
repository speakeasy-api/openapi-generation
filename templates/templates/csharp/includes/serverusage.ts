// @ts-ignore
function getServerReadmeContext(): ServerReadmeContext {
  return {
    ServerVariableSetter: "parameter",
    ServerByName: isCsharpV2() ? "server: SDKConfig.Server" : "server: string",
    ServerByIndex: "serverIndex: int",
    ServerByUrl: "serverUrl: string",
  };
}

// @ts-ignore
function templateCsharpServersTable(sdk: SDK): string {
  const servers = sdk.Servers;
  if (!isCsharpV2() || !servers?.ServerMap) {
    return templateServersTable(sdk);
  }

  const namedServers: Servers = {
    Default: servers.Default,
    ServerMap: servers.ServerMap,
    GetDefaultURL: (setDefaultVariables) =>
      servers.GetDefaultURL(setDefaultVariables),
    GetVariables: () => servers.GetVariables(),
    HasAbsoluteURL: () => servers.HasAbsoluteURL(),
    Servers: servers.Servers.map((server) => ({
      ID: `SDKConfig.Server.${sanitizeClassName(server.ID)}`,
      URL: server.URL,
      IsRelative: server.IsRelative,
      Comments: server.Comments,
      Variables: server.Variables,
    })),
  };
  return templateServersTable({ Servers: namedServers } as SDK);
}

unregisterTemplateFunc("templateServersTable");
registerTemplateFunc("templateServersTable", templateCsharpServersTable);

// @ts-ignore
function templateServerVariableSetter(v: ServerVariable): string {
  const fieldName = sanitizePrivateFieldName(v.Name);

  if (v.Type.Type.toString() == "enum") {
    return isCsharpV2()
      ? `${fieldName}: ${getSDKNamespace()}.${sanitizeEnumName(v.Type.Name)}`
      : `${fieldName}: ${sanitizeClass(v.Type, "", true)}`;
  }

  return `${fieldName}: ${sanitizeType(v.Type)}`;
}
registerTemplateFunc(
  "templateServerVariableSetter",
  templateServerVariableSetter,
);

// @ts-ignore
function templateUsageServerVariableValue(v: ServerVariable): string {
  const value = getUsageServerVariableValue(v);
  if (!isCsharpV2() || !v.Type.Enum) {
    return `"${value}"`;
  }

  const index = v.Type.Enum.Values.findIndex((option) => `${option}` === value);
  return `${sanitizeEnumName(v.Type.Name)}.${getEnumNames(v.Type)[index]}`;
}
