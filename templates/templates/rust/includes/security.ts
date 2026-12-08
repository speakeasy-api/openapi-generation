function templateRustSecurityScheme(
  field: FieldDef,
  valueExpr: string,
): string | null {
  const anno = field.Annotations?.Get("security");
  if (!anno) {
    return null;
  }

  const secType = `${anno.SecType}`.toLowerCase();
  const subType = `${anno.SubType}`.toLowerCase();

  if (
    (secType === "http" && subType === "bearer") ||
    (secType === "oauth2" && `${field.Type?.Type}` === "string") ||
    (secType === "openidconnect" && `${field.Type?.Type}` === "string")
  ) {
    return `req = req.bearer_auth(crate::utils::bearer_token(${valueExpr}));`;
  }

  if (secType === "http" && (subType === "basic" || subType === "custom")) {
    const username = field.Type.Fields.find(
      (f) => f.Annotations?.Get("security")?.FieldName === "username",
    );
    const password = field.Type.Fields.find(
      (f) => f.Annotations?.Get("security")?.FieldName === "password",
    );
    if (!username || !password) {
      return null;
    }

    const usernameExpr = `${valueExpr}.${sanitizeFieldName(username.Name)}`;
    const passwordExpr = `${valueExpr}.${sanitizeFieldName(password.Name)}`;

    return `req = req.basic_auth(${
      isRustOptionalField(username)
        ? `${usernameExpr}.clone().unwrap_or_default()`
        : `&${usernameExpr}`
    }, ${
      isRustOptionalField(password)
        ? `${passwordExpr}.as_ref()`
        : `Some(&${passwordExpr})`
    });`;
  }

  if (secType === "apikey" && subType === "header") {
    return `req = crate::utils::secret_header(req, ${rustStringLiteral(
      anno.FieldName,
    )}, ${valueExpr}.as_str());`;
  }

  if (secType === "apikey" && subType === "cookie") {
    return `req = crate::utils::secret_header(req, "Cookie", &format!("{}={}", ${rustStringLiteral(
      anno.FieldName,
    )}, ${valueExpr}));`;
  }

  if (secType === "apikey" && subType === "query") {
    return `req = req.query(&[(${rustStringLiteral(
      anno.FieldName,
    )}, ${valueExpr}.as_str())]);`;
  }

  return null;
}

function rustOnceAuthorized(apply: string, indent: string): string {
  if (!/req\.(bearer|basic)_auth\(/.test(apply)) {
    return `${indent}${apply}`;
  }

  return `${indent}if !authorized {\n${indent}    ${apply}\n${indent}    authorized = true;\n${indent}}`;
}

function templateRustSecurity(
  security: FieldDef | undefined,
  indent: string,
  selectable = false,
): string {
  const lines: string[] = [];
  const select = (field: FieldDef, block: string) =>
    selectable
      ? `${indent}if allowed.is_none_or(|allowed| allowed.contains(&${rustStringLiteral(
          field.Name,
        )})) {\n${block
          .split("\n")
          .map((line) => `    ${line}`)
          .join("\n")}\n${indent}}`
      : block;
  const fields = security?.Type?.Fields ?? [];
  const basicPart = (part: string) =>
    fields.find((field) => {
      const anno = field.Annotations?.Get("security");
      return (
        `${anno?.SecType}`.toLowerCase() === "http" &&
        `${anno?.SubType}`.toLowerCase() === "basic" &&
        `${field.Type?.Type}` === "string" &&
        `${anno?.FieldName}`.toLowerCase() === part
      );
    });
  const username = basicPart("username");
  const password = basicPart("password");

  if (username && password) {
    const usernameExpr = `security.${sanitizeFieldName(username.Name)}`;
    const passwordExpr = `security.${sanitizeFieldName(password.Name)}`;
    const apply = `req = req.basic_auth(${
      isRustOptionalField(username)
        ? `${usernameExpr}.clone().unwrap_or_default()`
        : `&${usernameExpr}`
    }, ${
      isRustOptionalField(password)
        ? `${passwordExpr}.as_ref()`
        : `Some(&${passwordExpr})`
    });`;

    lines.push(
      select(
        username,
        isRustOptionalField(username)
          ? `${indent}if ${usernameExpr}.is_some() {\n${rustOnceAuthorized(
              apply,
              `${indent}    `,
            )}\n${indent}}`
          : rustOnceAuthorized(apply, indent),
      ),
    );
  }

  for (const field of fields) {
    if (username && password && (field === username || field === password)) {
      continue;
    }

    const name = sanitizeFieldName(field.Name);
    const optional = isRustOptionalField(field);

    if (
      field.Annotations?.Get("security")?.Option &&
      `${field.Type?.Type}` === "class"
    ) {
      const nested = templateRustSecurity(field, `${indent}    `);
      if (!nested) {
        continue;
      }
      lines.push(
        select(
          field,
          optional
            ? `${indent}if let Some(security) = &security.${name} {\n${nested}\n${indent}}`
            : `${indent}{\n${indent}    let security = &security.${name};\n${nested}\n${indent}}`,
        ),
      );
      continue;
    }

    const apply = templateRustSecurityScheme(field, "value");

    if (!apply) {
      logger().Warn(
        `security scheme "${field.Name}" is not supported by the rust target and will not be applied to requests`,
      );
      continue;
    }

    const applied = rustOnceAuthorized(apply, `${indent}    `);
    lines.push(
      select(
        field,
        optional
          ? `${indent}if let Some(value) = &security.${name} {\n${applied}\n${indent}}`
          : `${indent}{\n${indent}    let value = &security.${name};\n${applied}\n${indent}}`,
      ),
    );
  }

  return lines.join("\n");
}

function templateRustSecurityEnv(security: FieldDef | undefined): string {
  const prefix = context.Global.Config.EnvVarPrefix;
  if (!prefix || !security?.Type) {
    return "";
  }

  const inits: string[] = [];
  for (const field of security.Type.Fields ?? []) {
    const name = sanitizeFieldName(field.Name);
    if (field.IsAdditionalProperties) {
      return "";
    } else if (isRustOptionalField(field)) {
      inits.push(`        ${name}: None,\n`);
    } else if (`${field.Type?.Type}` === "string") {
      inits.push(`        ${name}: String::new(),\n`);
    } else {
      return "";
    }
  }

  const lines: string[] = [];
  for (const field of security.Type.Fields ?? []) {
    if (
      `${field.Type?.Type}` !== "string" ||
      !templateRustSecurityScheme(field, "value")
    ) {
      continue;
    }

    const name = sanitizeFieldName(field.Name);
    const envVar = templateSecurityEnvVars(field);
    lines.push(
      `    if let Some(value) = std::env::var(${rustStringLiteral(
        envVar,
      )}).ok().filter(|value| !value.is_empty()) {\n        security.${name} = ${
        isRustOptionalField(field) ? "Some(value)" : "value"
      };\n        found = true;\n    }`,
    );
  }
  if (lines.length === 0) {
    return "";
  }

  return `    let mut security = ${rustType(security.Type)} {\n${inits.join(
    "",
  )}    };\n${lines.join("\n")}`;
}
