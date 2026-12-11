type CSharpModel = {
  Name: string;
  Type: TypeDef;
  OutputLocation: string;
};

// @ts-ignore
function getJsonAnnotation(fieldDef: FieldDef): JSONAnnotation | undefined {
  return Array.from(fieldDef.Annotations).find(
    (a) => a.Type().toString() === "json",
  ) as JSONAnnotation | undefined;
}

// @ts-ignore
function hasJsonAnnotation(fieldDef: FieldDef): boolean {
  return getJsonAnnotation(fieldDef) !== undefined;
}

// Returns true when a field must be emitted as OptionalNullable<T> rather than
// plain T?. Wrapping is required only when the spec distinguishes three
// states — absent / explicit null / set — which happens for optional+nullable
// schema fields under presenceAwareJsonSerialization.
//
// Excluded even when optional+nullable:
//   - PresenceAwareJSONSerialization disabled: legacy T? semantics, no tri-state needed.
//   - Const fields: value is fixed by the schema, absent vs null is meaningless.
//   - fields never used in a JSON body/response (no "json" annotation): the tri-state is
//     only observable through JSON serialization, so a form/multipart-only body field has
//     no absent/null/set distinction to preserve and stays plain T?.
//   - optionalNullableScope "writable-models" and the owning model is never sent in a
//     request: the SDK only ever reads it, so there is no absent/null decision to make.
//
// Note: OptionalNullable<T> has no meaning outside the JSON serializer. A component reached
// by more than one serializer (e.g. a JSON body field that is also a form/multipart field
// or a query/header parameter) carries the "json" annotation, so its fields stay wrapped to
// keep the JSON tri-state; the form/multipart serializers and the URL/header serializers
// then unwrap OptionalNullable<T> at serialization time (see Utilities.UnwrapValue() in
// RequestBodySerializer.cs, URLBuilder.cs and HeaderSerializer.cs). Path parameters are
// forced required upstream, so they are never optional and never wrapped.
// @ts-ignore
function needsOptionalNullableWrapper(
  fieldDef: FieldDef,
  owner: TypeDef,
): boolean {
  return (
    isPresenceAwareOptionalNullable(fieldDef) && isPresenceTrackedModel(owner)
  );
}
registerTemplateFunc(
  "needsOptionalNullableWrapper",
  needsOptionalNullableWrapper,
);

// @ts-ignore
function isPresenceAwareOptionalNullable(fieldDef: FieldDef): boolean {
  return (
    context.Global.Config.PresenceAwareJSONSerialization &&
    fieldDef.Optional &&
    fieldDef.Nullable &&
    !fieldDef.Const &&
    !isScalarOptionalNullableDecimal(fieldDef) &&
    hasJsonAnnotation(fieldDef)
  );
}

// @ts-ignore
function isPresenceTrackedModel(owner: TypeDef): boolean {
  if (context.Global.Config.OptionalNullableScope !== "writable-models") {
    return true;
  }
  return owner.UsedInRequest === true;
}

// NB: A scalar (non-array/non-map) bare-number `format: decimal` field is emitted as
// plain `decimal?` rather than OptionalNullable<decimal?>, even when optional+nullable.
//
// Root cause is Newtonsoft-specific: to dispatch to any JsonConverter, Json.NET first
// performs a generic reader.Read() that parses a scalar JSON number token as `double`
// (FloatParseHandling.Double) *before* the converter runs. So OptionalNullable<decimal?>
// would round-trip a JSON number at ~15 significant digits (silent precision loss), e.g.
// (decimal)(double)3.141592653589793 == 3.14159265358979
// @ts-ignore
function isScalarOptionalNullableDecimal(fieldDef: FieldDef): boolean {
  return (
    fieldDef.Type.Type.toString() === "decimal" &&
    fieldDef.Type.Format != "string"
  );
}

// Returns the C# expression reading `prop`'s value off `varName` for non-JSON
// (form/multipart) serialization. Under presenceAwareJsonSerialization the value is a
// JSON-only OptionalNullable<T> that must be unwrapped before it reaches the form/multipart
// serializers (see Utilities.UnwrapValue); otherwise it is read as-is.
// @ts-ignore
function templateGetPropValue(varName: string): string {
  const getter = `prop.GetValue(${varName})`;
  return context.Global.Config.PresenceAwareJSONSerialization
    ? `Utilities.UnwrapValue(${getter})`
    : getter;
}
registerTemplateFunc("templateGetPropValue", templateGetPropValue);

// @ts-ignore
function spreadAdditionalProperties(): boolean {
  return !!context.Global.Config.FixFlags?.["spreadAdditionalProperties"];
}
registerTemplateFunc("spreadAdditionalProperties", spreadAdditionalProperties);

// @ts-ignore
function parseDecimalStringsInvariant(): boolean {
  return !!context.Global.Config.FixFlags?.["parseDecimalStringsInvariant"];
}
registerTemplateFunc(
  "parseDecimalStringsInvariant",
  parseDecimalStringsInvariant,
);

// Additional properties are read as extension data, which tokenizes each value with
// the reader settings before conversion: ISO-shaped strings must stay strings.
// @ts-ignore
function dateParseHandlingNone(): boolean {
  return (
    !!context.Global.Config.PresenceAwareJSONSerialization ||
    spreadAdditionalProperties()
  );
}
registerTemplateFunc("dateParseHandlingNone", dateParseHandlingNone);

function getAdditionalPropertiesField(typeDef: TypeDef): FieldDef | undefined {
  if (!spreadAdditionalProperties()) return undefined;
  return typeDef.Fields?.find((f: FieldDef) => f.IsAdditionalProperties);
}

// @ts-ignore
function templateAdditionalPropertiesMembers(
  typeDef: TypeDef,
  className: string,
  usageLocation: string,
  indent: number,
): string {
  const apField = getAdditionalPropertiesField(typeDef);
  if (!apField) return "";

  const name = sanitizeFieldName(apField.Name, className);
  const valueType = sanitizeItemType(apField.Type, usageLocation, "", false);

  const declaredJsonNames: string[] = [];
  for (const field of typeDef.Fields) {
    if (field.IsAdditionalProperties) continue;
    for (const annotation of field.Annotations) {
      if (!annotation.IsType("json")) continue;
      const json = annotation as JSONAnnotation;
      if (json.Ignore) continue;
      declaredJsonNames.push(`"${escapeString(json.FieldName)}"`);
    }
  }

  const optionsArgs = [`new string[] { ${declaredJsonNames.join(", ")} }`];
  const itemConverter = getJsonConverterType(apField.Type.ItemType);
  if (itemConverter != "") {
    optionsArgs.push(`new ${itemConverter}()`);
  }
  const options = optionsArgs.join(", ");
  const utils = `global::${getScopeNamespace("utils", true)}`;

  return indentString(
    `

private static readonly ${utils}.AdditionalPropertiesOptions _additionalPropertiesOptions = new ${utils}.AdditionalPropertiesOptions(${options});

private ${utils}.AdditionalPropertiesAdapter<${valueType}>? _additionalPropertiesAdapter;

[JsonExtensionData]
private IDictionary<string, object?> _additionalPropertiesJson => _additionalPropertiesAdapter ??= new ${utils}.AdditionalPropertiesAdapter<${valueType}>(() => ${name}, value => ${name} = value, _additionalPropertiesOptions);`,
    indent,
  );
}
registerTemplateFunc(
  "templateAdditionalPropertiesMembers",
  templateAdditionalPropertiesMembers,
);

// Smart-union scoring (unionStrategy: populated-fields) relies on the Required
// JsonProperty attribute and OptionalNullable wrapper type, which are only emitted
// when presenceAwareJsonSerialization is enabled.
// @ts-ignore
function useSmartUnion(typeDef?: TypeDef): boolean {
  if (!context.Global.Config.PresenceAwareJSONSerialization) return false;
  if (context.Global.Config.UnionStrategy !== "populated-fields") return false;
  if (!typeDef) return true;
  const discriminated = !!typeDef.Discriminator?.TypePropertyName;
  if (discriminated) return false;
  return true;
}
registerTemplateFunc("useSmartUnion", useSmartUnion);

// @ts-ignore
function sanitizeModelFieldType(
  fieldDef: FieldDef,
  optional: boolean,
  usageLocation: string,
): string {
  return sanitizeType(fieldDef.Type, optional, usageLocation);
}
registerTemplateFunc("sanitizeModelFieldType", sanitizeModelFieldType);

// @ts-ignore
function templateFieldType(
  fieldDef: FieldDef,
  fallbackOptional: boolean,
  usageLocation: string,
  owner: TypeDef,
): string {
  if (!context.Global.Config.PresenceAwareJSONSerialization) {
    return sanitizeModelFieldType(fieldDef, fallbackOptional, usageLocation);
  }
  if (fieldDef.Const) {
    return sanitizeModelFieldType(fieldDef, fallbackOptional, usageLocation);
  }
  if (needsOptionalNullableWrapper(fieldDef, owner)) {
    const inner = sanitizeModelFieldType(fieldDef, true, usageLocation);
    return isCsharpV2()
      ? `global::${getModelNamespace("")}.OptionalNullable<${inner}>`
      : `OptionalNullable<${inner}>`;
  }
  return sanitizeModelFieldType(fieldDef, fallbackOptional, usageLocation);
}
registerTemplateFunc("templateFieldType", templateFieldType);

// @ts-ignore
function templateFieldDefault(fieldDef: FieldDef, owner: TypeDef): string {
  if (isDefaultedGlobalParameter(fieldDef)) {
    return "";
  }
  if (!context.Global.Config.PresenceAwareJSONSerialization) {
    return templateDefaultValue(fieldDef);
  }
  if (fieldDef.Const || fieldDef.Default) {
    return templateDefaultValue(fieldDef);
  }
  if (needsOptionalNullableWrapper(fieldDef, owner)) {
    return "";
  }
  if (
    fieldDef.Type.Type.toString() === "class" &&
    !fieldDef.Optional &&
    !fieldDef.Nullable
  ) {
    return " = new();";
  }
  return templateDefaultValue(fieldDef);
}
registerTemplateFunc("templateFieldDefault", templateFieldDefault);

// @ts-ignore
function templateShouldSerialize(
  fieldDef: FieldDef,
  className: string,
  owner: TypeDef,
): string {
  if (isCsharpV2() || !needsOptionalNullableWrapper(fieldDef, owner)) return "";
  const name = sanitizeFieldName(fieldDef.Name, className);
  return `\n        public bool ShouldSerialize${name}() => ${name}.IsSet;`;
}
registerTemplateFunc("templateShouldSerialize", templateShouldSerialize);

// @ts-ignore
function getModelJobs(types: BucketedTypes, path: string): Job[] {
  const jobs: Job[] = [];

  for (const [outputLocation, models] of sequencedMapEntries(types)) {
    for (const [, types] of sequencedMapEntries(models)) {
      for (const typeDef of types) {
        let modelName = typeDef.Name;

        const ctx: CSharpModel = {
          Name: modelName,
          Type: typeDef,
          OutputLocation: outputLocation,
        };

        jobs.push(
          createTemplateFileJob(
            `modelfile.cs.stmpl`,
            `${path}/${getModelsLocation(outputLocation)}/${sanitizeFileName(
              modelName,
            )}.cs`,
            ctx,
          ),
        );
      }
    }
  }

  return jobs;
}
