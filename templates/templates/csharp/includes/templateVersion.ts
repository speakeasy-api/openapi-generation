// @ts-ignore
function isCsharpV2(): boolean {
  return context.Global.Config.TemplateVersion == "v2";
}

registerTemplateFunc("isCsharpV2", isCsharpV2);

function configureAwait(): string {
  return isCsharpV2() ? ".ConfigureAwait(false)" : "";
}

registerTemplateFunc("configureAwait", configureAwait);

function systemType(name: string): string {
  if (!isCsharpV2()) {
    return name.split(".").pop()!;
  }
  return csharpV2ShortModelReferences
    ? `System.${name}`
    : `global::System.${name}`;
}

registerTemplateFunc("systemType", systemType);

function systemNamespace(name: string = ""): string {
  const namespace = name ? `System.${name}` : "System";
  return isCsharpV2() ? `global::${namespace}` : namespace;
}

registerTemplateFunc("systemNamespace", systemNamespace);
