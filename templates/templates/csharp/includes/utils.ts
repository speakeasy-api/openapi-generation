// @ts-ignore
function errorOnStreamEndBeforeSentinel(): boolean {
  return !!context.Global.Config.FixFlags?.["errorOnStreamEndBeforeSentinel"];
}
registerTemplateFunc(
  "errorOnStreamEndBeforeSentinel",
  errorOnStreamEndBeforeSentinel,
);

function getResponseUnionName(
  unionType: TypeDef,
  content: ResponseBodyContent,
): string {
  return `${sanitizeClassName(unionType.Name)}.Create${sanitizeClassName(
    sanitizeUnionTypeName(content.Content.Type),
  )}`;
}

function getResponseNullUnionName(unionType: TypeDef): string {
  return `${sanitizeClassName(unionType.Name)}.CreateNull()`;
}
