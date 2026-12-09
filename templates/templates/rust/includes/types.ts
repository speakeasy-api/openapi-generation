function rustScopeModule(scope: Scope): string {
  return rustModuleName(`${scope}`);
}

function rustTypeName(typeDef: TypeDef): string {
  return sanitizeClassName(typeDef.Name);
}

function isRustStringEnum(typeDef: TypeDef): boolean {
  return (
    `${typeDef.Type}` === "enum" && `${typeDef.Enum?.Type?.Type}` === "string"
  );
}

function isRustIntegerEnum(typeDef: TypeDef): boolean {
  return (
    `${typeDef.Type}` === "enum" &&
    ["integer", "int32"].includes(`${typeDef.Enum?.Type?.Type}`) &&
    typeDef.Enum.Values.length > 0 &&
    typeDef.Enum.Values.every((value) => /^-?\d+$/.test(`${value}`))
  );
}

function isRustEnumType(typeDef: TypeDef): boolean {
  return isRustStringEnum(typeDef) || isRustIntegerEnum(typeDef);
}

function rustTypePath(typeDef: TypeDef): string {
  return `crate::models::${rustScopeModule(typeDef.Scope)}::${rustTypeName(
    typeDef,
  )}`;
}

function rustType(typeDef: TypeDef): string {
  switch (`${typeDef.Type}`) {
    case "string":
      return typeDef.Format === "byte" ? "crate::types::Base64Bytes" : "String";
    case "date":
      return "crate::types::Date";
    case "date-time":
      return "crate::types::DateTime";
    case "bytes":
      return "crate::types::Base64Bytes";
    case "decimal":
      return typeDef.Format === "string"
        ? "crate::types::DecimalString"
        : "crate::types::Decimal";
    case "integer":
      return "i64";
    case "int32":
      return "i32";
    case "number":
      return "f64";
    case "float32":
      return "f32";
    case "boolean":
      return "bool";
    case "array":
    case "set":
    case "map": {
      const item = rustType(typeDef.ItemType);
      const value = typeDef.ContainsNull ? `Option<${item}>` : item;
      return `${typeDef.Type}` === "map"
        ? `std::collections::HashMap<String, ${value}>`
        : `Vec<${value}>`;
    }
    case "class":
    case "error":
    case "union":
      return rustTypePath(typeDef);
    case "enum":
      return isRustEnumType(typeDef)
        ? rustTypePath(typeDef)
        : rustType(typeDef.Enum.Type);
    default:
      return "serde_json::Value";
  }
}

function needsRustBox(typeDef: TypeDef): boolean {
  return (
    ["class", "error", "union"].includes(`${typeDef.Type}`) &&
    isPartOfCycle(typeDef)
  );
}

function isRustOptionalField(field: FieldDef): boolean {
  if (`${field.Annotations?.Get("param")?.ParamType}` === "pathParam") {
    return field.Optional;
  }

  return field.Optional || field.Nullable;
}

function isRustBinaryField(field: FieldDef): boolean {
  if (`${field.Type?.Type}` !== "bytes") {
    return false;
  }
  if (field.Annotations?.Get("multipartForm")?.Content) {
    return true;
  }

  const mediaType = field.Annotations?.Get("request")?.MediaType;
  return !!mediaType && !isRustJSONMediaType(mediaType);
}

function rustFieldBaseType(field: FieldDef): string {
  if (isRustBinaryField(field)) {
    return "crate::types::Binary";
  }

  const type = rustType(field.Type);
  return needsRustBox(field.Type) ? `Box<${type}>` : type;
}

function isRustTriStateField(field: FieldDef, wire: boolean): boolean {
  return (
    field.Optional &&
    field.Nullable &&
    (wire ||
      isRustJSONMediaType(field.Annotations?.Get("request")?.MediaType ?? ""))
  );
}

function rustFieldType(field: FieldDef, triState: boolean): string {
  const type = rustFieldBaseType(field);
  if (triState) {
    return `crate::Nullable<${type}>`;
  }
  return isRustOptionalField(field) ? `Option<${type}>` : type;
}

function rustStringLiteral(value: string): string {
  return JSON.stringify(`${value}`)
    .replace(/\$/g, "\\u{24}")
    .replace(/\\(\\|b|f|u([0-9a-fA-F]{4}))/g, (match, kind, hex) => {
      if (kind === "\\") {
        return match;
      }
      if (kind === "b") {
        return "\\u{8}";
      }
      if (kind === "f") {
        return "\\u{c}";
      }
      return /^d[89a-f]/i.test(hex) ? "\\u{fffd}" : `\\u{${hex}}`;
    });
}

function rustDocComment(comments: CommentDef | undefined, indent: string) {
  const text = [comments?.Summary, comments?.Description]
    .filter(Boolean)
    .join("\n\n")
    .trim();
  if (!text) {
    return "";
  }

  let fence: string | null = null;
  let inList = false;
  const lines = text.split(/\r?\n/).map((line) => {
    const marker = line.match(/^\s*(`{3,}|~{3,})\s*([^\s`]*)/);
    if (marker) {
      if (fence === null) {
        fence = marker[1][0];
        const language = marker[2].toLowerCase();
        if (!language) {
          return `${line.trimEnd()}text`;
        }
        if (language === "rust" || language === "rs") {
          return line.replace(marker[2], "rust,ignore");
        }
      } else if (marker[1][0] === fence && !marker[2]) {
        fence = null;
      }
      return line;
    }
    if (fence !== null || !line.trim()) {
      return line;
    }

    if (/^\s*([-*+]|\d+[.)])\s/.test(line)) {
      inList = true;
    } else if (!/^\s/.test(line)) {
      inList = false;
    } else if (!inList) {
      return line.replace(/^\s{4,}/, "   ");
    }
    return line;
  });

  return (
    lines
      .map((line) => `${indent}///${line ? ` ${line}` : ""}`.trimEnd())
      .join("\n") + "\n"
  );
}
