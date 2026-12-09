const rustKeywords = new Set([
  "abstract",
  "as",
  "async",
  "await",
  "become",
  "box",
  "break",
  "const",
  "continue",
  "crate",
  "do",
  "dyn",
  "else",
  "enum",
  "extern",
  "false",
  "final",
  "fn",
  "for",
  "gen",
  "if",
  "impl",
  "in",
  "let",
  "loop",
  "macro",
  "match",
  "mod",
  "move",
  "mut",
  "override",
  "priv",
  "pub",
  "ref",
  "return",
  "self",
  "static",
  "struct",
  "super",
  "trait",
  "true",
  "try",
  "type",
  "typeof",
  "unsafe",
  "unsized",
  "use",
  "virtual",
  "where",
  "while",
  "yield",
]);

const rustNonRawKeywords = new Set(["crate", "self", "super"]);

const rustReservedTypeNames = new Set([
  "Box",
  "Err",
  "None",
  "Ok",
  "Option",
  "Result",
  "Self",
  "Some",
  "String",
  "Vec",
]);

function sanitizeSnakeIdentifier(name: string): string {
  let ident = caser()
    .ToSnake(sanitizeName(name))
    .replace(/[^a-zA-Z0-9_]/g, "_")
    .toLowerCase();

  if (ident === "" || ident === "_") {
    ident = "value";
  }
  if (/^[0-9]/.test(ident)) {
    ident = `_${ident}`;
  }
  if (rustNonRawKeywords.has(ident)) {
    return `${ident}_`;
  }
  if (rustKeywords.has(ident)) {
    return `r#${ident}`;
  }

  return ident;
}

// @ts-ignore
function sanitizeFieldName(name: string): string {
  return sanitizeSnakeIdentifier(name);
}

registerTemplateFunc("sanitizeFieldName", sanitizeFieldName);

function rustMethodName(name: string): string {
  return sanitizeSnakeIdentifier(name);
}

function rustModuleName(name: string): string {
  return sanitizeSnakeIdentifier(name);
}

// @ts-ignore
function sanitizeClassName(name: string): string {
  let ident = caser()
    .ToPascal(sanitizeName(name))
    .replace(/[^a-zA-Z0-9]/g, "");

  if (ident === "") {
    ident = "Model";
  }
  if (/^[0-9]/.test(ident)) {
    ident = `N${ident}`;
  }
  if (rustReservedTypeNames.has(ident)) {
    ident = `${ident}Model`;
  }

  return ident;
}

registerTemplateFunc("sanitizeClassName", sanitizeClassName);

// @ts-ignore
function sanitizeFileName(name: string): string {
  return sanitizeFile(name, "").toLowerCase();
}

registerTemplateFunc("sanitizeFileName", sanitizeFileName);

// @ts-ignore
function sanitizeOutputLocation(outputLocation: string): string {
  if (!outputLocation) return outputLocation;
  return outputLocation
    .split("/")
    .map((segment) => sanitizeFile(segment, "").toLowerCase())
    .join("/");
}

// @ts-ignore
function templateNullValue(_fieldDef: FieldDef): string {
  return "None";
}

// @ts-ignore
function getEnumNamesFromValues(values: string[]): string[] {
  const taken = new Set<string>(["Unrecognized"]);

  return values.map((value) => {
    let ident = caser()
      .ToPascal(sanitizeName(`${value}`))
      .replace(/[^a-zA-Z0-9]/g, "");

    if (ident === "") {
      ident = "Empty";
    }
    if (/^[0-9]/.test(ident)) {
      ident = `N${ident}`;
    }
    if (ident === "Self") {
      ident = "SelfValue";
    }

    let name = ident;
    for (let i = 2; taken.has(name); i++) {
      name = `${ident}${i}`;
    }
    taken.add(name);

    return name;
  });
}

// @ts-ignore
function getEnumNames(type: TypeDef): string[] {
  return getEnumNamesFromValues(type.Enum.Values);
}
