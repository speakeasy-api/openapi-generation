// @ts-ignore
function templateJsonPropertyAttribute(name: string): string {
  const escapedName = name.replaceAll(`\\`, `\\\\`).replaceAll(`"`, `\\"`);
  return `[System.Text.Json.Serialization.JsonPropertyName("${escapedName}")]`;
}

unregisterTemplateFunc("templateJsonPropertyAttribute");
registerTemplateFunc(
  "templateJsonPropertyAttribute",
  templateJsonPropertyAttribute,
);

// @ts-ignore
function getModelBaseImports(imports: Set<string>): Set<string> {
  // v2 model files reference Utils types fully qualified.
  return imports;
}

// @ts-ignore
function getAnnotationImports(
  imports: Set<string>,
  fieldDef: FieldDef,
): Set<string> {
  // v2 fields carry typed source-generator attributes.
  for (const annotation of fieldDef.Annotations) {
    switch (annotation.Type().toString()) {
      case "form":
      case "multipartForm":
        imports = addImport(imports, "Generators.Serialization", true);
        break;
      case "param":
      case "security":
      case "request":
        imports = addImport(imports, "Generators.Params", true);
        break;
    }
  }
  return imports;
}

function isJsonContainer(t: TypeDef | undefined): boolean {
  return t?.Type?.toString() === "array" || t?.Type?.toString() === "map";
}

function formatConverterFactoryName(leaf: TypeDef): string {
  const t = leaf.Type.toString();
  if (t === "bigint") {
    return leaf.Format === "string"
      ? "BigIntegerStringJsonConverterFactory"
      : "BigIntegerJsonConverterFactory";
  }
  if (t === "decimal") {
    return leaf.Format === "string"
      ? "DecimalStringJsonConverterFactory"
      : "DecimalJsonConverterFactory";
  }
  if (t === "date-time") {
    return "DateTimeJsonConverterFactory";
  }
  if (t === "date" && requiresNodatime()) {
    return "LocalDateJsonConverterFactory";
  }
  return "";
}

// Descend through array/map containers to inspect the element type.
// Factory-based converters handle BigInteger inside List<>/Dictionary<,>.
// The format factories convert a value or one list/map level of values
// (FormatJsonConverters.CanConvert); deeper shapes keep the options' converters.
function getFormatConverterFactoryName(typeDef: TypeDef): string {
  const leaf = isJsonContainer(typeDef) ? typeDef.ItemType : typeDef;
  return leaf && !isJsonContainer(leaf) ? formatConverterFactoryName(leaf) : "";
}

function utilsTypeName(name: string): string {
  return `global::${getScopeNamespace("utils", true)}.${name}`;
}

const UNSUPPORTED_FORMAT_FACTORY = "UnsupportedFormatJsonConverterFactory<T>";

// No converter keeps the JSON strings of big integers and decimals nested
// deeper than the format factories reach.
// @ts-ignore
function getUnsupportedFormatConverterFactory(typeDef: TypeDef): string {
  if (!isJsonContainer(typeDef) || !isJsonContainer(typeDef.ItemType)) {
    return "";
  }
  let leaf = typeDef;
  while (leaf && isJsonContainer(leaf)) {
    leaf = leaf.ItemType;
  }
  const kind = leaf?.Type?.toString();
  if ((kind !== "bigint" && kind !== "decimal") || leaf.Format !== "string") {
    return "";
  }
  return utilsTypeName(
    `UnsupportedFormatJsonConverterFactory<${sanitizeType(
      typeDef,
      false,
      "",
    )}>`,
  );
}

// @ts-ignore
function getStjConverterFactory(typeDef: TypeDef): string {
  const name = getFormatConverterFactoryName(typeDef);
  return name ? utilsTypeName(name) : "";
}

const OPTIONAL_NULLABLE_CONVERTER = "OptionalNullableJsonConverter<T>";
const OPTIONAL_NULLABLE_FACTORY_CONVERTER =
  "OptionalNullableJsonConverter<T, TFactory>";
const STJ_FIELD_CONVERTERS = [
  OPTIONAL_NULLABLE_CONVERTER,
  OPTIONAL_NULLABLE_FACTORY_CONVERTER,
  "BigIntegerJsonConverterFactory",
  "BigIntegerStringJsonConverterFactory",
  "DecimalJsonConverterFactory",
  "DecimalStringJsonConverterFactory",
  "DateTimeJsonConverterFactory",
  "LocalDateJsonConverterFactory",
  UNSUPPORTED_FORMAT_FACTORY,
];

interface StjFieldConverter {
  Type: string;
  Converters: string[];
}

function getStjFieldConverter(fieldDef: FieldDef): StjFieldConverter | null {
  if (isStjJsonIgnored(fieldDef)) return null;

  const name = getFormatConverterFactoryName(fieldDef.Type);
  const factory = name
    ? utilsTypeName(name)
    : getUnsupportedFormatConverterFactory(fieldDef.Type);
  const converter = name || (factory ? UNSUPPORTED_FORMAT_FACTORY : "");
  if (needsOptionalNullableWrapper(fieldDef)) {
    const typeArgs = [sanitizeType(fieldDef.Type, true, "")];
    if (factory) {
      typeArgs.push(factory);
    }
    return {
      Type: `global::${getModelNamespace(
        "",
      )}.OptionalNullableJsonConverter<${typeArgs.join(", ")}>`,
      Converters: factory
        ? [OPTIONAL_NULLABLE_FACTORY_CONVERTER, converter]
        : [OPTIONAL_NULLABLE_CONVERTER],
    };
  }
  return factory ? { Type: factory, Converters: [converter] } : null;
}

let stjNamedConverters: Set<string> | null = null;

// Mirrors the model jobs: every bucketed type except enums and unions renders
// its fields through templateFieldAnnotations.
function collectStjNamedConverters(): Set<string> {
  if (stjNamedConverters) return stjNamedConverters;

  const named = new Set<string>();
  for (const [, buckets] of sequencedMapEntries(
    context.Global.AST.BucketedTypes,
  )) {
    for (const [, typeDefs] of sequencedMapEntries(buckets)) {
      for (const typeDef of typeDefs) {
        const kind = typeDef.Type?.toString();
        if (kind === "enum" || kind === "union") continue;
        for (const field of typeDef.Fields ?? []) {
          for (const c of getStjFieldConverter(field)?.Converters ?? []) {
            named.add(c);
          }
        }
      }
    }
  }
  stjNamedConverters = named;
  return named;
}

function stjConverterVisibility(converter: string): string {
  if (!STJ_FIELD_CONVERTERS.includes(converter)) {
    throw new Error(`stjConverterVisibility: unknown converter ${converter}`);
  }
  return collectStjNamedConverters().has(converter) ? "public" : "internal";
}

registerTemplateFunc("stjConverterVisibility", stjConverterVisibility);

function isJsonIgnoredAnnotation(
  fieldDef: FieldDef,
  annotation: JSONAnnotation,
): boolean {
  return annotation.Ignore || fieldDef.IsAdditionalProperties;
}

function isStjJsonIgnored(fieldDef: FieldDef): boolean {
  return getFieldAnnotations(fieldDef).some(
    (a) =>
      a.Type().toString() === "json" &&
      isJsonIgnoredAnnotation(fieldDef, a as JSONAnnotation),
  );
}

// @ts-ignore
function templateJSONAnnotation(
  fieldDef: FieldDef,
  annotation: JSONAnnotation,
): string {
  if (isJsonIgnoredAnnotation(fieldDef, annotation)) {
    return "[System.Text.Json.Serialization.JsonIgnore]";
  }

  return `[System.Text.Json.Serialization.JsonPropertyName("${jsonFieldNameLiteral(
    annotation,
  )}")]`;
}

function jsonFieldNameLiteral(annotation: JSONAnnotation): string {
  return escapeString(annotation.FieldName)
    .replaceAll(`\\`, `\\\\`)
    .replaceAll(`"`, `\\"`);
}

// @ts-ignore
function v2RequiredEligible(fieldDef: FieldDef): boolean {
  const annotation = getJsonAnnotation(fieldDef);
  return (
    annotation !== undefined &&
    !annotation.Ignore &&
    !fieldDef.Const &&
    !fieldDef.IsAdditionalProperties
  );
}

// @ts-ignore
function templateFieldAnnotations(fieldDef: FieldDef, indent: number): string {
  const resolved: string[] = [];

  const jsonIgnore = (condition: string) =>
    `[System.Text.Json.Serialization.JsonIgnore(Condition = global::System.Text.Json.Serialization.JsonIgnoreCondition.${condition})]`;

  for (const annotation of getFieldAnnotations(fieldDef)) {
    const anno = templateFieldAnnotation(fieldDef, annotation);
    if (anno) {
      resolved.push(anno);
    }
  }

  if (!isStjJsonIgnored(fieldDef)) {
    if (!fieldDef.Optional && v2RequiredEligible(fieldDef)) {
      resolved.push("[System.Text.Json.Serialization.JsonRequired]");
    }
    const converter = getStjFieldConverter(fieldDef);
    if (converter) {
      resolved.push(
        `[System.Text.Json.Serialization.JsonConverter(typeof(${converter.Type}))]`,
      );
    }
    if (needsOptionalNullableWrapper(fieldDef)) {
      resolved.push(jsonIgnore("WhenWritingDefault"));
    } else {
      if (
        (fieldDef.Optional || !fieldDef.Nullable) &&
        canFieldBeNull(fieldDef)
      ) {
        const emittedNullable =
          fieldDef.Nullable ||
          (!fieldDef.Const &&
            (fieldDef.Optional || fieldDef.Name === "ContentType"));
        const condition =
          isValueType(fieldDef.Type) && !emittedNullable
            ? "WhenWritingDefault"
            : "WhenWritingNull";
        resolved.push(jsonIgnore(condition));
      }
    }
  }

  if (fieldDef.Comments?.Deprecated) {
    resolved.unshift(
      templateDeprecationAnnotation(fieldDef.Comments, 0, "field", false),
    );
  }

  if (resolved.length == 0) {
    return "";
  }

  resolved.unshift("");

  return indentLines(resolved, indent);
}

unregisterTemplateFunc("templateFieldAnnotations");
registerTemplateFunc("templateFieldAnnotations", templateFieldAnnotations);

// @ts-ignore
function getJsonConverterType(_typeDef: TypeDef): string {
  return "";
}

// @ts-ignore
function templateSecurityAnnotation(annotation: SecurityAnnotation): string {
  const parts: string[] = [];
  if (annotation.Option) parts.push(`Option = true`);
  if (annotation.Scheme) {
    parts.push(`Scheme = true`);
    if (annotation.SecType) parts.push(`Type = "${annotation.SecType}"`);
    if (annotation.SubType) parts.push(`SubType = "${annotation.SubType}"`);
    if (annotation.Composite) parts.push(`Composite = true`);
  }
  const name = escapeString(annotation.FieldName);
  if (name) parts.push(`Name = "${name}"`);
  return `[SecurityParam(${parts.join(", ")})]`;
}

// @ts-ignore
function templateParamAnnotation(annotation: ParamAnnotation): string {
  const parts: string[] = [];
  const name = escapeString(annotation.Name);
  if (name) parts.push(`Name = "${name}"`);

  let attrName: string;
  switch (annotation.ParamType) {
    case "pathParam":
      attrName = "PathParam";
      if (annotation.Serialization) {
        parts.push(`Serialization = "${annotation.Serialization}"`);
      } else {
        if (annotation.Style && annotation.Style !== "simple")
          parts.push(`Style = "${annotation.Style}"`);
        if (annotation.Explode) parts.push(`Explode = true`);
      }
      break;
    case "queryParam":
      attrName = "QueryParam";
      if (annotation.Serialization) {
        parts.push(`Serialization = "${annotation.Serialization}"`);
      } else {
        if (annotation.Style && annotation.Style !== "form")
          parts.push(`Style = "${annotation.Style}"`);
        if (!annotation.Explode) parts.push(`Explode = false`);
      }
      break;
    case "header":
      attrName = "HeaderParam";
      if (annotation.Style && annotation.Style !== "simple")
        parts.push(`Style = "${annotation.Style}"`);
      if (annotation.Explode) parts.push(`Explode = true`);
      break;
    default:
      attrName = "PathParam";
  }

  return `[${attrName}(${parts.join(", ")})]`;
}

// @ts-ignore
function templateRequestAnnotation(annotation: RequestAnnotation): string {
  return `[RequestBody(MediaType = "${annotation.MediaType}")]`;
}

// @ts-ignore
function templateUnionFormAnnotation(discriminatorValue?: string): string {
  const annotations = [`[FormField()]`];

  if (discriminatorValue) {
    annotations.push(
      `[DiscriminatorValue(${sanitizeEnumValue(
        discriminatorValue,
        "string" as unknown as GojaEnum<DataType>,
      )})]`,
    );
  }

  return annotations.join("\n");
}

registerTemplateFunc(
  "templateUnionFormAnnotation",
  templateUnionFormAnnotation,
);

// @ts-ignore
function templateFormAnnotation(annotation: FormAnnotation): string {
  const parts: string[] = [];
  const name = escapeString(annotation.Name);
  if (name) parts.push(`Name = "${name}"`);
  if (annotation.JSON) parts.push(`IsJson = true`);
  if (annotation.Style && annotation.Style !== "form")
    parts.push(`Style = "${annotation.Style}"`);
  if (!annotation.Explode) parts.push(`Explode = false`);
  return `[FormField(${parts.join(", ")})]`;
}

// @ts-ignore
function templateMultipartFormAnnotation(
  annotation: MultipartFormAnnotation,
): string {
  const parts: string[] = [];
  if (annotation.File || annotation.Content) parts.push(`IsContent = true`);
  const name = escapeString(annotation.Name);
  if (name) parts.push(`Name = "${name}"`);
  if (annotation.JSON) parts.push(`IsJson = true`);
  return `[MultipartField(${parts.join(", ")})]`;
}

// @ts-ignore
function templateClassAnnotations(_typeDef: TypeDef, _indent: number): string {
  // Form bodies are serialized at the call site by templateApplyFormBody.
  return "";
}

unregisterTemplateFunc("templateClassAnnotations");
registerTemplateFunc("templateClassAnnotations", templateClassAnnotations);
