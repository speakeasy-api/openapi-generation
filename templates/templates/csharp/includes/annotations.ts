function getFieldAnnotations(fieldDef: FieldDef): Annotation[] {
  return [...fieldDef.Annotations].filter(
    (a) => a.Type().toString() !== "needsCasing",
  );
}

// @ts-ignore
function templateJsonPropertyAttribute(name: string): string {
  const escapedName = name.replaceAll(`\\`, `\\\\`).replaceAll(`"`, `\\"`);
  return `[JsonProperty("${escapedName}")]`;
}

registerTemplateFunc(
  "templateJsonPropertyAttribute",
  templateJsonPropertyAttribute,
);

function templateFieldAnnotation(
  fieldDef: FieldDef,
  annotation: Annotation,
  owner: TypeDef,
): string {
  switch (annotation.Type().toString()) {
    case "security":
      return templateSecurityAnnotation(annotation as SecurityAnnotation);
    case "json":
      return templateJSONAnnotation(
        fieldDef,
        annotation as JSONAnnotation,
        owner,
      );
    case "param":
      return templateParamAnnotation(annotation as ParamAnnotation);
    case "request":
      return templateRequestAnnotation(annotation as RequestAnnotation);
    case "multipartForm":
      return templateMultipartFormAnnotation(
        annotation as MultipartFormAnnotation,
      );
    case "form":
      return templateFormAnnotation(annotation as FormAnnotation);
    case "response":
      return "";
    case "encoding":
      // For event-stream fields, encoding annotations are typically used to specify
      // how the data should be serialized (e.g., "application/json")
      // For C#, we can return an empty string as the encoding is handled elsewhere
      return "";
    default:
      throw new Error(`unimplemented ${annotation.Type().toString()}`);
  }
}

// @ts-ignore
function templateFieldAnnotations(
  fieldDef: FieldDef,
  indent: number,
  owner: TypeDef,
): string {
  let resolved: string[] = [];
  let speakeasyMetadata: string[] = [];

  for (const annotation of getFieldAnnotations(fieldDef)) {
    const anno = templateFieldAnnotation(fieldDef, annotation, owner);
    if (anno.startsWith("[")) {
      resolved.push(anno);
    } else {
      speakeasyMetadata.push(anno);
    }
  }

  if (speakeasyMetadata.length > 0) {
    resolved.push(`[SpeakeasyMetadata("${speakeasyMetadata.join(" ")}")]`);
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

registerTemplateFunc("templateFieldAnnotations", templateFieldAnnotations);

// @ts-ignore
function templateClassAnnotations(_typeDef: TypeDef, _indent: number): string {
  return "";
}

registerTemplateFunc("templateClassAnnotations", templateClassAnnotations);

// @ts-ignore
function templateUnionConverterAnnotation(
  className: string,
  discriminator: any,
  nullable: boolean,
): string {
  if (isCsharpV2()) {
    if (discriminator) {
      return `[GenerateDiscriminatedUnionConverter(Nullable = ${nullable}, DiscriminatorField = ${sanitizeEnumValue(
        discriminator.TypePropertyName,
        dataType("string"),
      )})]`;
    }

    return `[GenerateUndiscriminatedUnionConverter(Nullable = ${nullable})]`;
  }

  return `[JsonConverter(typeof(${className}.${className}Converter))]`;
}

registerTemplateFunc(
  "templateUnionConverterAnnotation",
  templateUnionConverterAnnotation,
);

// @ts-ignore
function containsSpeakeasyMetadataAnnotation(fieldDef: FieldDef): boolean {
  for (const annotation of fieldDef.Annotations) {
    switch (annotation.Type().toString()) {
      case "security":
        return true;
      case "param":
        return true;
      case "request":
        return true;
      case "multipartForm":
        return true;
      case "form":
        return true;
    }
  }

  return false;
}

// @ts-ignore
function templateSecurityAnnotation(annotation: SecurityAnnotation): string {
  let name = escapeString(annotation.FieldName);

  let options = [];

  if (annotation.Option) {
    options.push(`option=true`);
  }
  if (annotation.Scheme) {
    options.push(`scheme=true`);
    options.push(`type=${annotation.SecType}`);

    if (annotation.SubType) {
      options.push(`subType=${annotation.SubType}`);
    }

    if (annotation.Composite) {
      options.push("composite=true");
    }
  }

  if (name) {
    options.push(`name=${name}`);
  }

  return `security:${options.join(",")}`;
}

function getJsonConverterType(typeDef: TypeDef): string {
  // Only use these serializers for bigint and decimal values to be encoded as strings.
  if (typeDef.Format == "string") {
    switch (typeDef.Type.toString()) {
      case "decimal":
        return "DecimalStrConverter";
      case "bigint":
        return "BigIntStrConverter";
    }
  }

  return "";
}

// @ts-ignore
function needsCustomJsonConverter(fieldDef: FieldDef): boolean {
  switch (fieldDef.Type.Type.toString()) {
    case "array":
    case "map":
      return getJsonConverterType(fieldDef.Type.ItemType) != "";
    default:
      return getJsonConverterType(fieldDef.Type) != "";
  }
}

type RequiredState = "Always" | "AllowNull" | "DisallowNull" | "Default";

// @ts-ignore
function requiredState(fieldDef: FieldDef): RequiredState {
  if (!fieldDef.Optional) return fieldDef.Nullable ? "AllowNull" : "Always";
  return fieldDef.Nullable ? "Default" : "DisallowNull";
}

// @ts-ignore
function templateJSONAnnotation(
  fieldDef: FieldDef,
  annotation: JSONAnnotation,
  owner: TypeDef,
): string {
  const wrapped = needsOptionalNullableWrapper(fieldDef, owner);
  if (
    annotation.Ignore &&
    context.Global.Config.PresenceAwareJSONSerialization &&
    !fieldDef.IsAdditionalProperties
  ) {
    return "[JsonIgnore]";
  }

  if (fieldDef.IsAdditionalProperties && spreadAdditionalProperties()) {
    return "[JsonIgnore]";
  }

  // Without the spreadAdditionalProperties fix flag, additionalProperties are emitted
  // as a literal "additionalProperties" wire key instead of being spread top-level
  // (JsonExtensionData semantics). The union scorer special-cases this key.
  const fieldName = fieldDef.IsAdditionalProperties
    ? "additionalProperties"
    : escapeString(annotation.FieldName);

  const jsonProperties: string[] = [`"${fieldName}"`];
  const jsonConverters: string[] = [];

  let fieldType = fieldDef.Type.Type.toString();
  let itemLevelConverter = false;
  switch (fieldType) {
    case "array":
    case "map":
      const itemConverterType = getJsonConverterType(fieldDef.Type.ItemType);
      if (itemConverterType != "") {
        if (wrapped) {
          jsonConverters.push(`typeof(${itemConverterType})`);
          itemLevelConverter = true;
        } else {
          jsonProperties.push(
            `ItemConverterType = typeof(${itemConverterType})`,
          );
        }
      }
      break;
    default:
      const converterType = getJsonConverterType(fieldDef.Type);
      if (converterType != "") {
        jsonConverters.push(`typeof(${converterType})`);
      }
      break;
  }

  const presenceAware =
    context.Global.Config.PresenceAwareJSONSerialization && !annotation.Ignore;

  if (presenceAware) {
    jsonProperties.push(
      `Required = Newtonsoft.Json.Required.${requiredState(fieldDef)}`,
    );
  }

  // Override global NullValueHandling.Ignore to write/read an explicit null
  const requiredNullable = !fieldDef.Optional && fieldDef.Nullable;
  const isUnion = fieldType === "union";
  if (
    isPresenceAwareOptionalNullable(fieldDef) ||
    isUnion ||
    requiredNullable
  ) {
    const disallowNull =
      presenceAware && fieldDef.Optional && !fieldDef.Nullable;
    if (!disallowNull) {
      jsonProperties.push("NullValueHandling = NullValueHandling.Include");
    }
  }

  const attributes = [`[JsonProperty(${jsonProperties.join(", ")})]`];
  if (jsonConverters.length > 0) {
    let jsonConverterType = jsonConverters.join(", ");
    if (wrapped) {
      const wrapperConverter = itemLevelConverter
        ? "OptionalNullableItemJsonConverter"
        : "OptionalNullableJsonConverter";

      jsonConverterType = `typeof(${wrapperConverter}), new object[] { ${jsonConverterType} }`;
    }

    attributes.push(`[JsonConverter(${jsonConverterType})]`);
  }

  return attributes.join("\n");
}

// @ts-ignore
function templateParamAnnotation(annotation: ParamAnnotation): string {
  let name = escapeString(annotation.Name);

  let serialization = "";
  if (annotation.Serialization) {
    serialization = `serialization=${annotation.Serialization},`;
  } else if (annotation.Style) {
    serialization = `style=${annotation.Style},explode=${
      annotation.Explode ? "true" : "false"
    },`;
  }

  const allowReserved = annotation.AllowReserved ? ",allowReserved=true" : "";

  return `${annotation.ParamType}:${serialization}name=${name}${allowReserved}`;
}

// @ts-ignore
function templateRequestAnnotation(annotation: RequestAnnotation): string {
  return `request:mediaType=${annotation.MediaType}`;
}

// @ts-ignore
function templateMultipartFormAnnotation(
  annotation: MultipartFormAnnotation,
): string {
  if (annotation.File) {
    return `multipartForm:file,name=${annotation.Name}`;
  }
  if (annotation.Content) {
    return `multipartForm:content`;
  }
  let json = "";
  if (annotation.JSON) {
    json = ",json";
  }
  return `multipartForm:name=${annotation.Name}${json}`;
}

// @ts-ignore
function templateFormAnnotation(annotation: FormAnnotation): string {
  let name = escapeString(annotation.Name);

  let serialization = "";
  if (annotation.JSON) {
    serialization = `,json`;
  } else if (annotation.Style) {
    serialization = `,style=${annotation.Style},explode=${
      annotation.Explode ? "true" : "false"
    }`;
  }

  return `form:name=${name}${serialization}`;
}

// @ts-ignore
function templateDeprecationAnnotation(
  comments: CommentDef | null,
  indent: number,
  type: "method" | "field" | "class",
  addLeadingNewLine: boolean = true,
): string {
  if (!comments || !comments.Deprecated) {
    return "";
  }

  const prefix = addLeadingNewLine ? "\n" : "";

  const message =
    type == "class"
      ? comments.DeprecationMessage
      : `This ${type} will be removed in a future release, please migrate away from it as soon as possible`;

  const replacement = comments.DeprecationReplacement
    ? `. Use ${sanitizeDeprecationReplacement(
        comments.DeprecationReplacement,
        type,
      )} instead`
    : "";

  return indentString(
    `${prefix}[Obsolete("${message}${replacement}")]`,
    indent,
  );
}

registerTemplateFunc(
  "templateDeprecationAnnotation",
  templateDeprecationAnnotation,
);

function typeReferencesDeprecated(
  typeDef: TypeDef | undefined,
  visited: Set<string> = new Set(),
): boolean {
  while (typeDef?.ItemType) typeDef = typeDef.ItemType;
  if (!typeDef) return false;
  if (typeDef.Comments?.Deprecated) return true;
  if (typeDef.Type.toString() !== "union" || typeDef.Truncated) return false;
  const id = typeDef.GetRegistrationID();
  if (visited.has(id)) return false;
  visited.add(id);
  return (typeDef.AssociatedTypes ?? []).some((t) =>
    typeReferencesDeprecated(t, visited),
  );
}
registerTemplateFunc("typeReferencesDeprecated", typeReferencesDeprecated);

function operationReferencesDeprecated(op: Operation): boolean {
  const visited = new Set<string>();
  const visitField = (f: FieldDef | undefined): boolean =>
    !!f && (!!f.Comments?.Deprecated || visitType(f.Type));
  const visitType = (t: TypeDef | undefined): boolean => {
    if (!t) return false;
    if (t.Comments?.Deprecated) return true;
    if (t.Truncated) return false;
    if (t.IsCustomType()) {
      const id = t.GetRegistrationID();
      if (visited.has(id)) return false;
      visited.add(id);
    }
    return (
      visitType(t.ItemType) ||
      (t.Fields ?? []).some(visitField) ||
      (t.AssociatedTypes ?? []).some(visitType) ||
      (t.Discriminator?.Mapping ?? []).some((m) => visitType(m.Type))
    );
  };

  return (
    visitField(op.Request?.Field) ||
    visitField(op.Request?.RequestBody) ||
    visitType(op.Response?.Type) ||
    (op.Response?.Responses ?? []).some((r) =>
      (r.Content ?? []).some((c) => visitField(c.Content)),
    )
  );
}
registerTemplateFunc(
  "operationReferencesDeprecated",
  operationReferencesDeprecated,
);

// MissingMemberHandling.Error (left-to-right union matching) rejects extension data members.
// @ts-ignore
function templateAdditionalPropertiesClassAnnotation(
  typeDef: TypeDef,
  indent: number,
): string {
  if (!getAdditionalPropertiesField(typeDef)) return "";
  return indentString(
    `
[JsonObject(MissingMemberHandling = global::Newtonsoft.Json.MissingMemberHandling.Ignore)]`,
    indent,
  );
}
registerTemplateFunc(
  "templateAdditionalPropertiesClassAnnotation",
  templateAdditionalPropertiesClassAnnotation,
);

//@ts-ignore
function templateUnionVariantAnnotations(): string {
  let annotations = '[SpeakeasyMetadata("form:explode=true")]';
  if (useSmartUnion()) {
    annotations = `[UnionVariant]\n${annotations}`;
  }

  return annotations;
}

registerTemplateFunc(
  "templateUnionVariantAnnotations",
  templateUnionVariantAnnotations,
);
