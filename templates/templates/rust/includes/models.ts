function isRustResponseEnvelope(typeDef: TypeDef): boolean {
  return (
    `${typeDef.Type}` === "class" &&
    typeDef.Fields.some((field) => `${field.Type?.Type}` === "response")
  );
}

let rustRequestWrappers: Set<string> | undefined;

function collectRustRequestWrappers(sdk: SDK, wrappers: Set<string>) {
  for (const operation of sdk.Operations ?? []) {
    const field = operation.Request?.Field;
    if (field?.Annotations?.Has("requestWrapper")) {
      wrappers.add(rustTypePath(field.Type));
    }
  }
  for (const subSDK of sdk.SubSDKs ?? []) {
    collectRustRequestWrappers(subSDK, wrappers);
  }
}

function isRustRequestWrapper(typeDef: TypeDef): boolean {
  if (!rustRequestWrappers) {
    rustRequestWrappers = new Set();
    collectRustRequestWrappers(context.Global.AST.MainSDK, rustRequestWrappers);
  }

  return rustRequestWrappers.has(rustTypePath(typeDef));
}

type RustStructField = {
  Name: string;
  Type: string;
  Inner: string;
  Kind: "required" | "optional" | "nullable" | "additional";
  Definition: TypeDef;
  Docs: string;
  Rendered: string;
};

function rustStructField(field: FieldDef, wire: boolean): RustStructField {
  const name = sanitizeFieldName(field.Name);
  const attrs: string[] = [];
  const inner = rustFieldBaseType(field);
  const triState = isRustTriStateField(field, wire);
  let type = rustFieldType(field, triState);
  let kind: RustStructField["Kind"] = triState
    ? "nullable"
    : field.Optional
    ? "optional"
    : "required";

  if (wire && field.IsAdditionalProperties) {
    type =
      `${field.Type.Type}` === "map"
        ? rustType(field.Type)
        : `std::collections::HashMap<String, ${rustType(field.Type)}>`;
    attrs.push("flatten");
    kind = "additional";
  } else if (wire) {
    const wireName =
      field.Annotations?.Get("json")?.FieldName ||
      field.OriginalName ||
      field.Name;
    if (wireName !== name) {
      attrs.push(`rename = ${rustStringLiteral(wireName)}`);
    }
    if (field.Optional) {
      const skip = triState
        ? "crate::Nullable::is_undefined"
        : "Option::is_none";
      attrs.push("default", `skip_serializing_if = "${skip}"`);
    } else if (field.Nullable) {
      // A custom deserializer makes Serde require the key even for Option<T>.
      attrs.push(`deserialize_with = "serde::Deserialize::deserialize"`);
    }
  }

  const attr = attrs.length > 0 ? `    #[serde(${attrs.join(", ")})]\n` : "";

  return {
    Name: name,
    Definition: field.Type,
    Docs: rustDocComment(field.Comments, "    "),
    Type: type,
    Inner: inner,
    Kind: kind,
    Rendered: `${rustDocComment(
      field.Comments,
      "    ",
    )}${attr}    pub ${name}: ${type},\n`,
  };
}

function rustAcceptsInto(field: RustStructField, type: string): boolean {
  return (
    type === "String" ||
    type === "serde_json::Value" ||
    type.startsWith("Option<") ||
    type.startsWith("Box<") ||
    type.startsWith("crate::types::") ||
    `${field.Definition.Type}` === "union" ||
    (isRustStringEnum(field.Definition) && field.Definition.Enum.Open)
  );
}

function templateRustStructImpl(
  name: string,
  fields: RustStructField[],
  extra: string,
  paramsName: string,
): string[] {
  const required = fields.filter((field) => field.Kind === "required");
  const named =
    required.length > 3 ||
    required.filter((field) => field.Type === "String").length > 1;
  const params = named
    ? [
        `/// The required fields for [\`${name}::new\`].\npub struct ${paramsName} {\n${required
          .map(
            (field) => `${field.Docs}    pub ${field.Name}: ${field.Type},\n`,
          )
          .join("")}}\n`,
      ]
    : [];
  const generic =
    !named && required.some((field) => rustAcceptsInto(field, field.Type));
  const forward = generic && required.length > 1;
  const args = named
    ? `params: ${paramsName}`
    : required
        .map((field) => {
          const type = rustAcceptsInto(field, field.Type)
            ? `impl Into<${field.Type}>`
            : field.Type;
          return `${field.Name}: ${type}`;
        })
        .join(", ");
  const converted = (field: RustStructField) =>
    rustAcceptsInto(field, field.Type) ? `${field.Name}.into()` : field.Name;
  const forwarding = forward
    ? `        Self::new_inner(${required
        .map(converted)
        .join(", ")})\n    }\n\n    fn new_inner(${required
        .map((field) => `${field.Name}: ${field.Type}`)
        .join(", ")}) -> Self {\n`
    : "";
  const inits = fields
    .map((field) => {
      switch (field.Kind) {
        case "required": {
          const value = named
            ? `params.${field.Name}`
            : forward
            ? field.Name
            : converted(field);
          return value === field.Name
            ? `            ${field.Name},\n`
            : `            ${field.Name}: ${value},\n`;
        }
        case "additional":
          return `            ${field.Name}: Default::default(),\n`;
        case "nullable":
          return `            ${field.Name}: crate::Nullable::Undefined,\n`;
        default:
          return `            ${field.Name}: None,\n`;
      }
    })
    .join("");

  const taken = new Set<string>(["new"]);
  const setters = fields
    .filter((field) => field.Kind === "optional" || field.Kind === "nullable")
    .map((field) => {
      const setter = `with_${field.Name.replace(/^r#/, "")}`;
      if (taken.has(setter)) {
        return "";
      }
      taken.add(setter);

      const doc = `    /// Sets \`${field.Name}\`.\n`;
      const into = rustAcceptsInto(field, field.Inner);
      const argType = into ? `impl Into<${field.Inner}>` : field.Inner;
      const value = into ? "value.into()" : "value";
      const wrap =
        field.Kind === "nullable" ? "crate::Nullable::Value" : "Some";
      const withValue = `\n${doc}    pub fn ${setter}(mut self, value: ${argType}) -> Self {\n        self.${field.Name} = ${wrap}(${value});\n        self\n    }\n`;
      if (field.Kind !== "nullable") return withValue;

      const nullSetter = `with_null_${field.Name.replace(/^r#/, "")}`;
      if (taken.has(nullSetter)) return withValue;
      taken.add(nullSetter);
      return `${withValue}\n    /// Sends \`${field.Name}\` as an explicit null.\n    pub fn ${nullSetter}(mut self) -> Self {\n        self.${field.Name} = crate::Nullable::Null;\n        self\n    }\n`;
    })
    .join("");

  return [
    ...params,
    `impl ${name} {\n    /// Creates a value from its required fields.\n${
      forward ? "    #[inline]\n" : ""
    }    pub fn new(${args}) -> Self {\n${forwarding}        Self {\n${inits}${extra}        }\n    }\n${setters}}\n`,
  ];
}

function templateRustStruct(
  typeDef: TypeDef,
  modelPaths: Set<string>,
): string[] {
  const wire = !isRustRequestWrapper(typeDef);
  const derives = ["Debug", "Clone", "PartialEq"];
  const fields = typeDef.Fields.filter(
    (field) => `${field.Type?.Type}` !== "response",
  ).map((field) => rustStructField(field, wire));
  const name = rustTypeName(typeDef);
  let paramsSuffix = "Params";
  for (let i = 2; modelPaths.has(rustTypePath(typeDef) + paramsSuffix); i++) {
    paramsSuffix = `Params${i}`;
  }
  const paramsName = name + paramsSuffix;
  const secret = typeDef.Fields.some(
    (field) => field.Annotations?.Get("security"),
  );
  if (wire) {
    derives.push(...(secret ? ["Deserialize"] : ["Serialize", "Deserialize"]));
  }
  if (fields.every((field) => field.Kind !== "required")) {
    derives.splice(2, 0, "Default");
  }
  if (secret) {
    derives.splice(derives.indexOf("Debug"), 1);
  }
  const debug = secret
    ? [
        `impl std::fmt::Debug for ${name} {\n    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n        f.debug_struct(${rustStringLiteral(
          name,
        )}).finish_non_exhaustive()\n    }\n}\n`,
      ]
    : [];
  const header = `${rustDocComment(
    typeDef.Comments,
    "",
  )}#[derive(${derives.join(", ")})]\n#[non_exhaustive]\n`;

  if (fields.length === 0 && wire) {
    return [
      `${header}pub struct ${name} {\n    #[serde(flatten)]\n    pub additional_properties: std::collections::HashMap<String, serde_json::Value>,\n}\n`,
      ...templateRustStructImpl(
        name,
        fields,
        "            additional_properties: Default::default(),\n",
        paramsName,
      ),
      ...debug,
    ];
  }

  return [
    `${header}pub struct ${name} {\n${fields
      .map((field) => field.Rendered)
      .join("")}}\n`,
    ...templateRustStructImpl(name, fields, "", paramsName),
    ...debug,
  ];
}

function templateRustIntegerEnum(typeDef: TypeDef): string[] {
  const name = rustTypeName(typeDef);
  const repr = rustType(typeDef.Enum.Type);
  const values = typeDef.Enum.Values.map((value) => `${value}`);
  const names = getEnumNamesFromValues(
    typeDef.Enum.Names?.length === values.length
      ? typeDef.Enum.Names
      : values.map((value) => value.replace(/^-/, "Minus")),
  );

  let variants = names.map((variant) => `    ${variant},\n`).join("");
  if (typeDef.Enum.Open) {
    variants += `    /// A value this version of the SDK does not recognize.\n    Unrecognized(${repr}),\n`;
  }

  const toArms = names
    .map((variant, i) => `            ${name}::${variant} => ${values[i]},\n`)
    .join("");
  const fromArms = names
    .map(
      (variant, i) => `            ${values[i]} => Ok(${name}::${variant}),\n`,
    )
    .join("");
  const unrecognizedTo = typeDef.Enum.Open
    ? `            ${name}::Unrecognized(value) => *value,\n`
    : "";
  const fallback = typeDef.Enum.Open
    ? `            other => Ok(${name}::Unrecognized(other)),\n`
    : `            other => Err(serde::de::Error::custom(format!(\n                "unrecognized ${name} value {}",\n                other\n            ))),\n`;

  return [
    `${rustDocComment(
      typeDef.Comments,
      "",
    )}#[derive(Debug, Clone, PartialEq, Eq, Hash)]\n#[non_exhaustive]\npub enum ${name} {\n${variants}}\n`,
    `impl ${name} {\n    /// The value sent to and received from the API.\n    pub fn value(&self) -> ${repr} {\n        match self {\n${toArms}${unrecognizedTo}        }\n    }\n}\n`,
    `impl Serialize for ${name} {\n    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {\n        self.value().serialize(serializer)\n    }\n}\n`,
    `impl<'de> Deserialize<'de> for ${name} {\n    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {\n        match ${repr}::deserialize(deserializer)? {\n${fromArms}${fallback}        }\n    }\n}\n`,
  ];
}

function templateRustEnum(typeDef: TypeDef): string[] {
  const name = rustTypeName(typeDef);

  if (isRustIntegerEnum(typeDef)) {
    return templateRustIntegerEnum(typeDef);
  }

  if (!isRustStringEnum(typeDef)) {
    return [
      `${rustDocComment(typeDef.Comments, "")}pub type ${name} = ${rustType(
        typeDef.Enum.Type,
      )};\n`,
    ];
  }

  const names = getEnumNamesFromValues(
    typeDef.Enum.Names?.length === typeDef.Enum.Values.length
      ? typeDef.Enum.Names
      : typeDef.Enum.Values,
  );

  let variants = typeDef.Enum.Values.map(
    (value, i) =>
      `    #[serde(rename = ${rustStringLiteral(value)})]\n    ${names[i]},\n`,
  ).join("");
  let arms = typeDef.Enum.Values.map(
    (value, i) =>
      `            ${name}::${names[i]} => ${rustStringLiteral(value)},\n`,
  ).join("");

  const fromArms = typeDef.Enum.Values.map(
    (value, i) =>
      `            ${rustStringLiteral(value)} => ${name}::${names[i]},\n`,
  ).join("");

  if (typeDef.Enum.Open) {
    variants += `    /// A value this version of the SDK does not recognize.\n    #[serde(untagged)]\n    Unrecognized(String),\n`;
    arms += `            ${name}::Unrecognized(value) => value,\n`;
  }

  return [
    `${rustDocComment(
      typeDef.Comments,
      "",
    )}#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[non_exhaustive]\npub enum ${name} {\n${variants}}\n`,
    `impl ${name} {\n    /// The value sent to and received from the API.\n    pub fn as_str(&self) -> &str {\n        match self {\n${arms}        }\n    }\n}\n`,
    `impl std::fmt::Display for ${name} {\n    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n        f.write_str(self.as_str())\n    }\n}\n`,
    `impl AsRef<str> for ${name} {\n    fn as_ref(&self) -> &str {\n        self.as_str()\n    }\n}\n`,
    ...(typeDef.Enum.Open
      ? [
          `impl From<&str> for ${name} {\n    fn from(value: &str) -> Self {\n        match value {\n${fromArms}            other => ${name}::Unrecognized(other.to_owned()),\n        }\n    }\n}\n`,
          `impl From<String> for ${name} {\n    fn from(value: String) -> Self {\n        Self::from(value.as_str())\n    }\n}\n`,
        ]
      : [
          `impl std::str::FromStr for ${name} {\n    type Err = String;\n\n    fn from_str(value: &str) -> Result<Self, Self::Err> {\n        match value {\n${fromArms.replace(
            / => (.*),\n/g,
            " => Ok($1),\n",
          )}            other => Err(format!(${rustStringLiteral(
            `unrecognized ${name} value {:?}`,
          )}, other)),\n        }\n    }\n}\n`,
        ]),
  ];
}

function rustUnionVariantName(typeDef: TypeDef): string {
  switch (`${typeDef.Type}`) {
    case "class":
    case "error":
    case "union":
      return rustTypeName(typeDef);
    case "enum":
      return isRustEnumType(typeDef)
        ? rustTypeName(typeDef)
        : rustUnionVariantName(typeDef.Enum.Type);
    case "string":
      return "Str";
    case "decimal":
      return typeDef.Format === "string" ? "DecimalString" : "Decimal";
    case "date":
      return "Date";
    case "date-time":
      return "DateTime";
    case "bytes":
      return "Bytes";
    case "integer":
      return "Integer";
    case "int32":
      return "Int32";
    case "number":
      return "Number";
    case "float32":
      return "Float32";
    case "boolean":
      return "Boolean";
    case "array":
    case "set":
      return `ArrayOf${rustUnionVariantName(typeDef.ItemType)}`;
    case "map":
      return `MapOf${rustUnionVariantName(typeDef.ItemType)}`;
    default:
      return "Any";
  }
}

function templateRustUnion(typeDef: TypeDef): string[] {
  const name = rustTypeName(typeDef);
  const members = typeDef.AssociatedTypes ?? [];
  const fullNames = new Set(members.map(rustUnionVariantName));
  const seen = new Set<string>(["Self", "Unknown"]);
  const variants = members.map((member) => {
    const full = rustUnionVariantName(member);
    const suffix = full.startsWith(name) ? full.slice(name.length) : "";
    let stem = full;
    if (
      ["class", "error", "union", "enum"].includes(`${member.Type}`) &&
      /^[A-Z][A-Za-z0-9]*$/.test(suffix) &&
      !fullNames.has(suffix) &&
      suffix !== "Self" &&
      suffix !== "Unknown"
    ) {
      stem = suffix;
    }
    if (stem === "Unknown" || stem === "Self") stem += "Value";
    let variant = stem;
    if (seen.has(variant) || (stem !== full && fullNames.has(stem))) {
      let index = 2;
      do {
        variant = `${stem}${index++}`;
      } while (seen.has(variant) || fullNames.has(variant));
    }
    seen.add(variant);

    const inner = rustType(member);
    return {
      member,
      variant,
      type: needsRustBox(member) ? `Box<${inner}>` : inner,
    };
  });

  const mappings = (typeDef.Discriminator?.Mapping ?? []).map((mapping) => ({
    tag: mapping.Name,
    variant: variants.find(
      (v) =>
        `${v.member.Type}` === "class" &&
        rustTypePath(v.member) === rustTypePath(mapping.Type),
    ),
  }));
  const discriminated =
    mappings.length > 0 &&
    !!typeDef.Discriminator?.TypePropertyName &&
    mappings.every((mapping) => mapping.variant);

  let body = variants.map((v) => `    ${v.variant}(${v.type}),\n`).join("");
  if (typeDef.IsUnionOpen) {
    body += `    /// A value this version of the SDK does not recognize.\n    Unknown(serde_json::Value),\n`;
  }

  const scored = !discriminated && variants.length > 1;
  const derives =
    discriminated || scored
      ? "Debug, Clone, PartialEq, Serialize"
      : "Debug, Clone, PartialEq, Serialize, Deserialize";
  const out = [
    `${rustDocComment(
      typeDef.Comments,
      "",
    )}#[derive(${derives})]\n#[serde(untagged)]\n#[non_exhaustive]\npub enum ${name} {\n${body}}\n`,
  ];

  const conversions = new Map<string, string | null>();
  const addConversion = (source: string, variant: string, value: string) => {
    if (conversions.has(source) || source === rustTypePath(typeDef)) {
      conversions.set(source, null);
    } else {
      conversions.set(
        source,
        `impl ::std::convert::From<${source}> for ${name} {\n    fn from(value: ${source}) -> Self {\n        Self::${variant}(${value})\n    }\n}\n`,
      );
    }
  };
  for (const { member, variant, type } of variants) {
    addConversion(type, variant, "value");
    if (needsRustBox(member)) {
      addConversion(rustType(member), variant, "Box::new(value)");
    }
  }
  if (typeDef.IsUnionOpen) {
    addConversion("serde_json::Value", "Unknown", "value");
  }
  for (const conversion of conversions.values()) {
    if (conversion) out.push(conversion);
  }

  if (discriminated) {
    const property = rustStringLiteral(typeDef.Discriminator.TypePropertyName);
    const arms = mappings
      .map(
        (mapping) =>
          `            ${rustStringLiteral(
            mapping.tag,
          )} => serde_json::from_value::<${rustType(
            mapping.variant.member,
          )}>(value)\n                .map(${
            mapping.variant.type === rustType(mapping.variant.member)
              ? `${name}::${mapping.variant.variant}`
              : `|v| ${name}::${mapping.variant.variant}(From::from(v))`
          })\n                .map_err(serde::de::Error::custom),\n`,
      )
      .join("");
    const fallback = typeDef.IsUnionOpen
      ? `            _ => Ok(${name}::Unknown(value)),\n`
      : `            other => Err(serde::de::Error::custom(format!(\n                "unrecognized {} value {:?}",\n                ${property}, other\n            ))),\n`;

    out.push(
      `impl<'de> Deserialize<'de> for ${name} {\n    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {\n        let value = serde_json::Value::deserialize(deserializer)?;\n        let tag = value\n            .get(${property})\n            .and_then(serde_json::Value::as_str)\n            .unwrap_or_default()\n            .to_owned();\n        match tag.as_str() {\n${arms}${fallback}        }\n    }\n}\n`,
    );
  }

  if (scored) {
    const attempts = variants
      .map(
        (v) =>
          `        if let Ok(v) = serde_json::from_value::<${rustType(
            v.member,
          )}>(value.clone()) {\n            let score = ${
            isRustEnumType(v.member) && v.member.Enum.Open
              ? `if matches!(v, ${rustType(
                  v.member,
                )}::Unrecognized(_)) { 0 } else { crate::utils::union_score(&value, &v) }`
              : `crate::utils::union_score(&value, &v)`
          };\n            if best.as_ref().is_none_or(|(s, _)| score > *s) {\n                best = Some((score, ${name}::${
            v.variant
          }(${
            v.type === rustType(v.member) ? "v" : "From::from(v)"
          })));\n            }\n        }\n`,
      )
      .join("");
    const fallback = typeDef.IsUnionOpen
      ? `Ok(${name}::Unknown(value))`
      : `Err(serde::de::Error::custom(${rustStringLiteral(
          `data did not match any variant of ${name}`,
        )}))`;

    out.push(
      `impl<'de> Deserialize<'de> for ${name} {\n    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {\n        let value = serde_json::Value::deserialize(deserializer)?;\n        let mut best: Option<(usize, ${name})> = None;\n${attempts}        match best {\n            Some((_, v)) => Ok(v),\n            None => ${fallback},\n        }\n    }\n}\n`,
    );
  }

  return out;
}

function templateRustModel(
  typeDef: TypeDef,
  modelPaths: Set<string>,
): string[] {
  switch (`${typeDef.Type}`) {
    case "class":
    case "error":
      return templateRustStruct(typeDef, modelPaths);
    case "enum":
      return templateRustEnum(typeDef);
    case "union":
      return templateRustUnion(typeDef);
    default:
      return [];
  }
}

function collectRustModels(): RustModelItem[] {
  const models: RustModelItem[] = [];
  const seenBody = new Map<string, string>();

  const definitions = sequencedMapEntries(
    context.Global.AST.BucketedTypes,
  ).flatMap(([, bucket]) =>
    sequencedMapEntries(bucket).flatMap(([, types]) => types),
  );
  const modelPaths = new Set(definitions.map(rustTypePath));
  for (const typeDef of definitions) {
    if (isRustResponseEnvelope(typeDef)) {
      continue;
    }

    const path = rustTypePath(typeDef);
    const items = templateRustModel(typeDef, modelPaths);
    const rendered = items.join("\n");
    if (seenBody.has(path)) {
      if (rendered && rendered !== seenBody.get(path)) {
        logger().Warn(
          `type "${rustTypeName(
            typeDef,
          )}" is defined more than once with different shapes; the rust target keeps the first definition`,
        );
      }
      continue;
    }
    if (!rendered) {
      continue;
    }
    seenBody.set(path, rendered);

    models.push({
      Path: path,
      Module: rustScopeModule(typeDef.Scope),
      Items: items,
    });
  }

  return models.concat(Array.from(rustSuccessEnums.values()));
}

function groupRustModels(
  models: RustModelItem[],
  gates: Map<string, string>,
): Map<string, string[]> {
  const modules = new Map<string, string[]>();

  for (const model of models) {
    const gate = gates.get(model.Path);
    if (!modules.has(model.Module)) {
      modules.set(model.Module, []);
    }
    modules
      .get(model.Module)
      .push(
        model.Items.map((item) => (gate ? `${gate}\n${item}` : item)).join(
          "\n",
        ),
      );
  }

  return modules;
}
