function getFormAnnotation(field: FieldDef): FormAnnotation | null {
  for (const annotation of field.Annotations) {
    if (annotation.Type().toString() === "form")
      return annotation as FormAnnotation;
  }
  return null;
}

function hasFormFields(typeDef: TypeDef | undefined): boolean {
  return Boolean(typeDef?.Fields?.some((field) => getFormAnnotation(field)));
}

function formFieldName(
  field: FieldDef,
  annotation: FormAnnotation | null,
): string {
  return annotation?.Name || getJsonAnnotation(field)?.FieldName || field.Name;
}

function formWireName(
  field: FieldDef,
  annotation: FormAnnotation | null,
): string {
  return escapeString(formFieldName(field, annotation));
}

function formExplode(annotation: FormAnnotation | null): boolean {
  return annotation?.Explode ?? true;
}

function assertSupportedFormStyle(annotation: FormAnnotation | null): void {
  const style = annotation?.Style || "form";
  if (style !== "form") {
    throw new Error(`Unsupported form style for C# v2 AOT form body: ${style}`);
  }
}

// Source generation names the JsonMetadataServices converter after TypeInfoPropertyName;
// JsonMetadataServices only defines .NET type names (BooleanConverter, not BoolConverter).
const PRIMITIVE_ALIAS_TO_NET: Record<string, string> = {
  bool: "Boolean",
  byte: "Byte",
  sbyte: "SByte",
  char: "Char",
  short: "Int16",
  ushort: "UInt16",
  int: "Int32",
  uint: "UInt32",
  long: "Int64",
  ulong: "UInt64",
  float: "Single",
  double: "Double",
  decimal: "Decimal",
  string: "String",
  object: "Object",
};

function netTypeForCSharpAlias(name: string): string | null {
  return PRIMITIVE_ALIAS_TO_NET[name] ?? null;
}

// Renders a collection element for the JsonContext
function jsonContextItemType(
  typeDef: TypeDef,
  annotateNullableReferenceItems: boolean,
): string {
  if (!typeDef.ItemType) {
    throw new Error(
      `jsonContextItemType: collection "${typeDef.Name}" (kind ${typeDef.Type}) has no ItemType`,
    );
  }
  const contextType = csharpTypeForJsonContext(
    typeDef.ItemType,
    annotateNullableReferenceItems,
  );

  // A nullable value-type element inside a List<>/Dictionary<> must be rendered as
  // `T?` in the JsonContext so the registered JsonTypeInfo<T> matches the model's
  // declared collection element type; otherwise typed AddJson<T> cannot infer T
  if (typeDef.ContainsNull && isValueType(typeDef.ItemType)) {
    return `${contextType}?`;
  }

  if (
    annotateNullableReferenceItems &&
    typeDef.ContainsNull &&
    !isValueType(typeDef.ItemType)
  ) {
    return `${contextType}?`;
  }

  return contextType;
}

function csharpTypeForJsonContext(
  typeDef: TypeDef,
  annotateNullableReferenceItems = false,
): string {
  switch (typeDef.Type.toString()) {
    case "class":
    case "enum":
    case "union":
      return `${getModelNamespace(
        typeDef.OutputLocation,
        true,
      )}.${sanitizeClassName(typeDef.Name)}`;
    case "error":
      // Register the `<X>Payload` DTO: the exception wrapper would make source generation
      // walk System.Exception members that require unreferenced code.
      return `${getModelNamespace(
        typeDef.OutputLocation,
        true,
      )}.${sanitizeClassName(typeDef.Name)}Payload`;
    case "array":
      return `System.Collections.Generic.List<${jsonContextItemType(
        typeDef,
        annotateNullableReferenceItems,
      )}>`;
    case "map":
      return `System.Collections.Generic.Dictionary<string, ${jsonContextItemType(
        typeDef,
        annotateNullableReferenceItems,
      )}>`;
    default: {
      const raw = sanitizeType(typeDef, false, "");
      const mapped = netTypeForCSharpAlias(raw);
      return mapped ? `System.${mapped}` : raw;
    }
  }
}

function isWireEnum(typeDef: TypeDef | undefined): boolean {
  if (typeDef?.Type.toString() !== "enum") return false;
  const enumType = typeDef.Enum?.Type?.Type?.toString();
  return (
    enumType === "string" ||
    enumType === "int32" ||
    enumType === "int64" ||
    enumType === "integer"
  );
}

// Utilities.ValueToString cannot map a closed enum to its wire value without reflection
// (it would emit the member name) and does not know class-based open enums, so enum values,
// including collection items, are converted at the call site.
function wireValueExpr(
  access: string,
  typeDef: TypeDef,
  nullable: boolean,
): string {
  const kind = typeDef.Type.toString();
  if (isWireEnum(typeDef)) {
    const acc = nullable ? `${access}?` : access;
    return typeDef.Enum?.Open ? `${acc}.Value` : `${acc}.Value()`;
  }
  if ((kind !== "array" && kind !== "map") || !isWireEnum(typeDef.ItemType)) {
    return access;
  }
  return projectItemsExpr(access, typeDef, nullable, (v) =>
    wireValueExpr(v, typeDef.ItemType, typeDef.ContainsNull),
  );
}

function projectItemsExpr(
  access: string,
  collection: TypeDef,
  nullable: boolean,
  item: (itemAccess: string) => string,
): string {
  const linq = "global::System.Linq.Enumerable";
  // The null test proves every `?.` receiver non-null; repeating `?.` in the
  // projection would hide that from nullable analysis (CS8604).
  const source = nullable ? access.replaceAll("?.", ".") : access;
  const projected =
    collection.Type.toString() === "array"
      ? `${linq}.ToList(${linq}.Select(${source}, __e => ${item("__e")}))`
      : `${linq}.ToDictionary(${source}, __kv => __kv.Key, __kv => ${item(
          "__kv.Value",
        )})`;
  return nullable ? `(${access} == null ? null : ${projected})` : projected;
}

function isUnionType(typeDef: TypeDef | undefined): boolean {
  return typeDef?.Type.toString() === "union";
}

function formValueExpr(
  access: string,
  typeDef: TypeDef,
  nullable: boolean,
): string {
  const kind = typeDef.Type.toString();
  if ((kind === "array" || kind === "map") && isUnionType(typeDef.ItemType)) {
    return projectItemsExpr(access, typeDef, nullable, (v) =>
      formItemValueExpr(v, typeDef.ItemType, typeDef.ContainsNull),
    );
  }
  return wireValueExpr(access, typeDef, nullable);
}

function formItemValueExpr(
  access: string,
  itemType: TypeDef,
  nullable: boolean,
): string {
  return isUnionType(itemType)
    ? unionItemValueExpr(access, itemType, access, itemType)
    : wireValueExpr(access, itemType, nullable);
}

function unionVariants(
  typeDef: TypeDef,
): Array<{ property: string; variant: TypeDef }> {
  const variants = typeDef.Discriminator?.Mapping
    ? typeDef.Discriminator.Mapping.map((m) => m.Type)
    : typeDef.AssociatedTypes ?? [];
  const seen = new Set<string>();
  const result: Array<{ property: string; variant: TypeDef }> = [];
  for (const variant of variants) {
    const property = sanitizeUnionVariantFieldName(variant, typeDef);
    if (seen.has(property)) continue;
    seen.add(property);
    result.push({ property, variant });
  }
  return result;
}

function unknownPrimitiveExpr(access: string): string {
  const utilsNs = getScopeNamespace("utils", true);
  return `global::${utilsNs}.Utilities.UnknownPrimitiveToString(((global::${getModelNamespace(
    "",
  )}.IOpenUnion)${access}).GetUnknownRaw())`;
}

function unionItemValueExpr(
  access: string,
  unionType: TypeDef,
  itemAccess: string,
  itemType: TypeDef,
): string {
  const branches = unionVariants(unionType).map(({ property, variant }) => {
    const variantAccess = `${access}.${property}`;
    let value: string;
    switch (variant.Type.toString()) {
      case "union":
        value = unionItemValueExpr(
          variantAccess,
          variant,
          itemAccess,
          itemType,
        );
        break;
      case "array":
      case "map":
      case "class":
        value = `global::System.Text.Json.JsonSerializer.Serialize(${itemAccess}, ${jsonTypeInfoRef(
          itemType,
        )})`;
        break;
      default:
        value = wireValueExpr(variantAccess, variant, true);
    }
    return `${variantAccess} != null ? (object?)${value}`;
  });
  if (branches.length === 0 && !unionType.IsUnionOpen) return "(object?)null";
  const fallback = unionType.IsUnionOpen
    ? unknownPrimitiveExpr(access)
    : "null";
  const chain = branches.reduceRight(
    (rest, branch) => `${branch} : (${rest})`,
    fallback,
  );
  return `(${access} == null ? null : (${chain}))`;
}

let unionLocalCounter = 0;

function resetUnionLocals(): void {
  unionLocalCounter = 0;
}

function emitUnionVariants(
  sourceExpr: string,
  typeDef: TypeDef,
  emitVariant: (access: string, variant: TypeDef) => string[],
  emitUnknown: ((unknownExpr: string) => string[]) | null,
  guarded: boolean,
): string[] {
  const isLocal = /^[A-Za-z_][A-Za-z0-9_]*$/.test(sourceExpr);
  const union = isLocal ? sourceExpr : `__union${unionLocalCounter++}`;
  const branches = unionVariants(typeDef).map(({ property, variant }) => {
    const access = `${union}.${property}`;
    return `if (${access} != null)
{
${indentString(emitVariant(access, variant).join("\n"), 1)}
}`;
  });
  if (typeDef.IsUnionOpen && emitUnknown) {
    branches.push(`{
${indentString(emitUnknown(unknownPrimitiveExpr(union)).join("\n"), 1)}
}`);
  }
  if (branches.length === 0) return [];
  const chain = branches.join("\nelse ");
  if (isLocal) return [chain];
  if (guarded) return [`var ${union} = ${sourceExpr};\n${chain}`];
  return [
    `var ${union} = ${sourceExpr};
if (${union} != null)
{
${indentString(chain, 1)}
}`,
  ];
}

function scalarValueExpr(prop: string, field: FieldDef): string {
  return wireValueExpr(prop, field.Type, field.Nullable || field.Optional);
}

function jsonTypeInfoName(typeDef: TypeDef): string {
  switch (typeDef.Type.toString()) {
    case "class":
    case "enum":
    case "union":
      return `${getJsonContextBucketPrefix(
        typeDef.OutputLocation,
      )}${sanitizeClassName(typeDef.Name)}`;
    case "error":
      // See csharpTypeForJsonContext: errors register the Payload DTO.
      return `${getJsonContextBucketPrefix(
        typeDef.OutputLocation,
      )}${sanitizeClassName(typeDef.Name)}Payload`;
  }

  // Scalars must use the bare .NET type name (see PRIMITIVE_ALIAS_TO_NET); collection
  // names only need to be unique within the context.
  const kind = typeDef.Type?.toString() ?? "";
  if (kind !== "array" && kind !== "map") {
    const raw = sanitizeType(typeDef, false, "");
    const mapped = netTypeForCSharpAlias(raw);
    if (mapped) return mapped;
    // Non-aliased primitives: `byte[]` → `ByteArray`, `int?` → `Int`.
    const stripped = raw.replaceAll("global::", "").replace(/\[\]/g, " Array");
    const segments = stripped.split(/[^A-Za-z0-9_]+/).filter(Boolean);
    return sanitizeClassName(segments.join(" ")) || raw;
  }

  // A nullable value-type element adds a `Nullable` token:
  // `Dictionary<string, decimal?>` → `...DictionaryStringSystemDecimalNullable`.
  return jsonTypeInfoNameForContextType(csharpTypeForJsonContext(typeDef));
}

function jsonTypeInfoNameForContextType(contextType: string): string {
  const raw = contextType
    .replaceAll("global::", "")
    .replaceAll("?", " Nullable ");
  return sanitizeClassName(raw.replaceAll(/[^A-Za-z0-9_]+/g, " "));
}

function registeredJsonContextType(typeDef: TypeDef): string {
  return globalJsonContextType(
    registeredJsonTypeInfoType(jsonTypeInfoName(typeDef)),
  );
}

function jsonTypeInfoRef(typeDef: TypeDef): string {
  return `global::${getJsonContextNamespace()}.JsonOptions.GetTypeInfo<${registeredJsonContextType(
    typeDef,
  )}>()`;
}

function emitFormField(
  pairsVar: string,
  sourceExpr: string,
  field: FieldDef,
  parentType: TypeDef,
  forceAnnotation: FormAnnotation | null = null,
): string[] {
  const annotation = forceAnnotation ?? getFormAnnotation(field);
  assertSupportedFormStyle(annotation);

  const utilsNs = getScopeNamespace("utils", true);
  const fs = `global::${utilsNs}.FormSerializer`;
  const prop = wrappedFieldAccess(
    `${sourceExpr}.${sanitizeField(field, parentType)}`,
    field,
  );
  const name = formWireName(field, annotation);
  const explode = formExplode(annotation);

  if (annotation?.JSON) {
    return [
      `${fs}.AddJson(${pairsVar}, "${name}", ${prop}, ${jsonTypeInfoRef(
        field.Type,
      )});`,
    ];
  }

  switch (field.Type.Type.toString()) {
    case "array":
      return [
        `${fs}.AddList(${pairsVar}, "${name}", ${formValueExpr(
          prop,
          field.Type,
          true,
        )}, ${explode});`,
      ];
    case "map":
      return [
        `${fs}.AddMap(${pairsVar}, "${name}", ${formValueExpr(
          prop,
          field.Type,
          true,
        )}, ${explode});`,
      ];
    case "class":
      return emitFormObject(pairsVar, prop, field.Type, name, explode);
    case "union":
      return emitFormUnion(
        pairsVar,
        prop,
        field.Type,
        formFieldName(field, annotation),
        true,
      );
    default:
      return [
        `${fs}.AddScalar(${pairsVar}, "${name}", ${scalarValueExpr(
          prop,
          field,
        )});`,
      ];
  }
}

function isScalarFormField(
  field: FieldDef,
  annotation: FormAnnotation | null,
): boolean {
  if (annotation?.JSON) return false;

  switch (field.Type.Type.toString()) {
    case "array":
    case "map":
    case "class":
    case "union":
      return false;
    default:
      return true;
  }
}

function emitScalarFormFields(
  pairsVar: string,
  sourceExpr: string,
  fields: Array<{ field: FieldDef; annotation: FormAnnotation | null }>,
  parentType: TypeDef,
): string[] {
  if (fields.length === 0) return [];

  const utilsNs = getScopeNamespace("utils", true);
  const fs = `global::${utilsNs}.FormSerializer`;
  return fields.map(({ field, annotation }) => {
    const name = formWireName(field, annotation);
    const prop = wrappedFieldAccess(
      `${sourceExpr}.${sanitizeField(field, parentType)}`,
      field,
    );
    return `${fs}.AddScalar(${pairsVar}, "${name}", ${scalarValueExpr(
      prop,
      field,
    )});`;
  });
}

function emitFormFields(
  pairsVar: string,
  sourceExpr: string,
  fields: FieldDef[],
  parentType: TypeDef,
): string[] {
  const lines: string[] = [];
  let scalarFields: Array<{
    field: FieldDef;
    annotation: FormAnnotation | null;
  }> = [];

  const flushScalars = () => {
    lines.push(
      ...emitScalarFormFields(pairsVar, sourceExpr, scalarFields, parentType),
    );
    scalarFields = [];
  };

  for (const field of fields) {
    const annotation = getFormAnnotation(field);
    if (!annotation && !getJsonAnnotation(field)?.FieldName) continue;

    if (isScalarFormField(field, annotation)) {
      assertSupportedFormStyle(annotation);
      scalarFields.push({ field, annotation });
      continue;
    }

    flushScalars();
    lines.push(
      ...emitFormField(pairsVar, sourceExpr, field, parentType, annotation),
    );
  }

  flushScalars();
  return lines;
}

function emitFormObject(
  pairsVar: string,
  sourceExpr: string,
  typeDef: TypeDef,
  name: string,
  explode: boolean,
): string[] {
  const utilsNs = getScopeNamespace("utils", true);
  const fs = `global::${utilsNs}.FormSerializer`;
  const nestedPairs = "__nestedForm";
  const nestedLines = emitFormFields(
    nestedPairs,
    sourceExpr,
    typeDef.Fields ?? [],
    typeDef,
  );

  if (nestedLines.length === 0) {
    return [`${fs}.AddScalar(${pairsVar}, "${name}", ${sourceExpr});`];
  }

  return [
    `if (${sourceExpr} != null)
{
    ${fs}.AddObjectFlatten(${pairsVar}, "${name}", ${nestedPairs} =>
    {
${indentString(nestedLines.join("\n"), 2)}
    }, ${explode});
}`,
  ];
}

function emitDirectFormBody(
  pairsVar: string,
  sourceExpr: string,
  typeDef: TypeDef,
  name: string,
  nullable = true,
  guarded = false,
): string[] {
  const utilsNs = getScopeNamespace("utils", true);
  const fs = `global::${utilsNs}.FormSerializer`;
  const guard = (body: string): string[] => [
    guarded
      ? body
      : `if (${sourceExpr} != null)
{
${indentString(body, 1)}
}`,
  ];
  switch (typeDef.Type.toString()) {
    case "map":
      return guard(`foreach (var kv in ${sourceExpr})
{
    ${pairsVar}.Add(new(kv.Key, global::${utilsNs}.Utilities.ValueToString(${formItemValueExpr(
      "kv.Value",
      typeDef.ItemType,
      typeDef.ContainsNull,
    )})));
}`);
    case "array":
      return guard(
        `${fs}.AddList(${pairsVar}, "${escapeString(name)}", ${formValueExpr(
          sourceExpr,
          typeDef,
          false,
        )}, true);`,
      );
    case "class":
      return emitFormFields(
        pairsVar,
        sourceExpr,
        typeDef.Fields ?? [],
        typeDef,
      );
    case "union":
      return emitFormUnion(pairsVar, sourceExpr, typeDef, name, false, guarded);
    default:
      return [
        `${fs}.AddScalar(${pairsVar}, "${escapeString(name)}", ${wireValueExpr(
          sourceExpr,
          typeDef,
          nullable,
        )});`,
      ];
  }
}

function emitFormUnion(
  pairsVar: string,
  sourceExpr: string,
  typeDef: TypeDef,
  name: string,
  withUnknown: boolean,
  guarded = false,
): string[] {
  const fs = `global::${getScopeNamespace("utils", true)}.FormSerializer`;
  return emitUnionVariants(
    sourceExpr,
    typeDef,
    (access, variant) =>
      isUnionType(variant)
        ? emitFormUnion(pairsVar, access, variant, name, withUnknown, true)
        : emitDirectFormBody(pairsVar, access, variant, name, true, true),
    withUnknown
      ? (unknownExpr) => [
          `${fs}.AddScalar(${pairsVar}, "${escapeString(
            name,
          )}", ${unknownExpr});`,
        ]
      : null,
    guarded,
  );
}

function emitBodyNullGuard(sourceExpr: string, bodyField: FieldDef): string {
  const condition =
    sourceExpr !== "request" && canFieldBeNull(bodyField)
      ? `request == null || ${sourceExpr} == null`
      : "request == null";
  const nullBranch =
    !bodyField.Nullable && !bodyField.Optional
      ? `throw new System.ArgumentNullException(nameof(request), "request body is required");`
      : `httpRequest.Content = null;`;
  return `if (${condition})
{
    ${nullBranch}
}`;
}

// @ts-ignore
function templateApplyFormBody(op: Operation): string {
  if (!op.Request?.RequestBody) return "";
  resetUnionLocals();

  const request = op.Request;
  const bodyField = request.RequestBody;
  const pairsVar = "__form";
  const requestType = request.Field?.Type;
  const utilsNs = getScopeNamespace("utils", true);
  const fs = `global::${utilsNs}.FormSerializer`;

  let sourceExpr = "request";
  let sourceType = bodyField.Type;

  if (requestType && hasFormFields(requestType)) {
    sourceType = requestType;
  } else if (request.Field && request.Field.Name !== bodyField.Name) {
    sourceExpr = `request.${sanitizeField(bodyField, requestType)}`;
  }

  const bodyLines =
    sourceType === requestType && hasFormFields(requestType)
      ? emitFormFields(
          pairsVar,
          sourceExpr,
          requestType.Fields ?? [],
          requestType,
        )
      : emitDirectFormBody(
          pairsVar,
          sourceExpr,
          bodyField.Type,
          bodyField.Name,
          bodyField.Nullable || bodyField.Optional,
        );

  return `${emitBodyNullGuard(sourceExpr, bodyField)}
else
{
    var ${pairsVar} = ${fs}.CreatePairs();
${indentString(bodyLines.join("\n"), 1)}
    httpRequest.Content = ${fs}.FromPairs(${pairsVar});
}`;
}

registerTemplateFunc("templateApplyFormBody", templateApplyFormBody);
