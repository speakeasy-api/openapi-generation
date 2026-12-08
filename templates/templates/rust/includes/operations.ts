type RustOperationPlan = {
  params: string;
  build: string[];
  returnType: string;
  reader: string;
  pagination?: string;
};

function isRustJSONMediaType(mediaType: string): boolean {
  const base = `${mediaType}`.split(";")[0].trim().toLowerCase();
  return base === "application/json" || base.endsWith("+json");
}

function findRustSuccessContent(
  operation: Operation,
): ResponseBodyContent | null | undefined {
  let sawSuccess = false;

  for (const response of operation.Response?.Responses ?? []) {
    if (response.Error) {
      continue;
    }
    if (!response.Code.some((code) => /^2/.test(code))) {
      continue;
    }
    sawSuccess = true;

    for (const content of response.Content ?? []) {
      if (content.Content) {
        return content;
      }
    }
  }

  return sawSuccess ? null : undefined;
}

function hasRustEmptySuccess(operation: Operation): boolean {
  return (operation.Response?.Responses ?? []).some(
    (response) =>
      !response.Error &&
      response.Code.some((code) => /^2/.test(code)) &&
      !(response.Content ?? []).some((content) => content.Content),
  );
}

function findRustGlobal(anno: ParamAnnotation): FieldDef | undefined {
  if (!anno?.HasGlobal) {
    return undefined;
  }

  return (context.Global.AST.MainSDK.Globals?.Fields ?? []).find((field) => {
    const globalAnno = field.Annotations?.Get("param");
    return (
      globalAnno &&
      globalAnno.Name === anno.Name &&
      `${globalAnno.ParamType}` === `${anno.ParamType}`
    );
  });
}

function templateRustRetries(operation: Operation): string {
  const retries = operation.Extensions?.Retries;
  const backoff = retries?.Backoff;
  if (!retries || `${retries.Strategy}` !== "backoff" || !backoff) {
    return "None";
  }

  const float = (value: number) =>
    /[.e]/.test(`${value}`) ? `${value}` : `${value}.0`;
  const codes = (retries.StatusCodes ?? [])
    .map((code) => rustStringLiteral(code))
    .join(", ");

  return `Some(crate::retries::RetryConfig::backoff(${Math.round(
    backoff.InitialInterval ?? 500,
  )}, ${Math.round(backoff.MaxInterval ?? 60000)}, ${float(
    backoff.Exponent ?? 1.5,
  )}, ${Math.round(backoff.MaxElapsedTime ?? 3600000)}, &[${codes}], ${
    retries.RetryConnectionErrors ? "true" : "false"
  }))`;
}

function rustFormFieldName(field: FieldDef): string {
  return (
    field.Annotations?.Get("form")?.Name ||
    field.Annotations?.Get("multipartForm")?.Name ||
    field.OriginalName ||
    field.Name
  );
}

function templateRustFormBody(bodyField: FieldDef): string[] {
  const lines = [`let mut form: Vec<(String, String)> = Vec::new();`];

  switch (`${bodyField.Type.Type}`) {
    case "class":
      for (const field of bodyField.Type.Fields ?? []) {
        const anno = field.Annotations?.Get("form");
        const name = rustStringLiteral(rustFormFieldName(field));
        const value = `&body.${sanitizeFieldName(field.Name)}`;
        lines.push(
          anno?.JSON
            ? `crate::utils::push_form_json(&mut form, ${name}, ${value})?;`
            : `crate::utils::push_query(&mut form, ${name}, ${value}, ${
                anno && !anno.Explode ? "false" : "true"
              })?;`,
        );
      }
      break;
    case "map":
      lines.push(`crate::utils::push_query(&mut form, "", body, true)?;`);
      break;
    default:
      throw new Error(
        `a form request body of type "${bodyField.Type.Type}" is not supported by the rust target yet`,
      );
  }

  lines.push(
    `req = req.header("Content-Type", "application/x-www-form-urlencoded").body(crate::utils::form_body(&form));`,
  );

  return lines;
}

function templateRustMultipartBody(bodyField: FieldDef): string[] {
  if (`${bodyField.Type.Type}` !== "class") {
    throw new Error(
      `a multipart request body of type "${bodyField.Type.Type}" is not supported by the rust target yet`,
    );
  }

  const lines = [`let mut form = crate::utils::Multipart::new();`];

  for (const field of bodyField.Type.Fields ?? []) {
    const anno = field.Annotations?.Get("multipartForm");
    const name = rustStringLiteral(rustFormFieldName(field));
    const value = `body.${sanitizeFieldName(field.Name)}`;

    if (!anno?.File) {
      lines.push(
        `form.field(${name}, &${value}, ${anno?.JSON ? "true" : "false"})?;`,
      );
      continue;
    }

    const isArray = ["array", "set"].includes(`${field.Type.Type}`);
    const fileType = isArray ? field.Type.ItemType : field.Type;
    const content = (fileType.Fields ?? []).find(
      (f) => f.Annotations?.Get("multipartForm")?.Content,
    );
    const fileName = (fileType.Fields ?? []).find((f) => f !== content);
    if (!content || !fileName) {
      throw new Error(
        `multipart file field "${field.Name}" has a shape the rust target does not support yet`,
      );
    }

    let files = `std::iter::once(&${value})`;
    if (field.Optional && field.Nullable) {
      files = `${value}.iter().flatten()`;
    } else if (isRustOptionalField(field)) {
      files = `${value}.iter()`;
    }
    if (isArray) {
      files += `.flatten()`;
    }

    const part = (f: FieldDef) =>
      isRustOptionalField(f)
        ? `file.${sanitizeFieldName(f.Name)}.as_deref().unwrap_or_default()`
        : `&file.${sanitizeFieldName(f.Name)}`;
    lines.push(
      `for file in ${files} {`,
      `    form.file(${name}, ${part(fileName)}, ${part(content)});`,
      `}`,
    );
  }

  lines.push(
    `req = req.header("Content-Type", form.content_type()).body(form.finish());`,
  );

  return lines;
}

function templateRustPagination(operation: Operation): string {
  const pagination = operation.Extensions.Pagination;
  const outputs = pagination.Outputs;
  const path = (dot: string) =>
    `&[${(dot ? dot.split(".") : [])
      .map((segment) => rustStringLiteral(segment))
      .join(", ")}]`;

  if (!outputs?.CanUseDotNotation) {
    throw new Error(
      "pagination outputs must be simple JSONPath expressions for the rust target",
    );
  }

  const input = (type: string): string | undefined => {
    const found = (pagination.Inputs ?? []).find((i) => `${i.Type}` === type);
    if (!found) {
      return undefined;
    }

    if (`${found.In}` === "requestBody") {
      const mediaType =
        operation.Request?.RequestBody?.Annotations?.Get("request")?.MediaType;
      if (!mediaType || !isRustJSONMediaType(mediaType)) {
        throw new Error(
          `pagination input "${found.Name}" needs a JSON request body`,
        );
      }
    } else if (
      !(operation.Request?.Params?.QueryParams ?? []).some(
        (param) => param.Field.Annotations.Get("param")?.Name === found.Name,
      )
    ) {
      throw new Error(
        `pagination input "${found.Name}" is not a query parameter of the operation`,
      );
    }

    return `PageInput { name: ${rustStringLiteral(found.Name)}, body: ${
      `${found.In}` === "requestBody" ? "true" : "false"
    } }`;
  };
  const optional = (value: string | undefined) =>
    value ? `Some(${value})` : "None";

  switch (`${pagination.Type}`) {
    case "url":
      if (!outputs.NextURLDot) {
        throw new Error("url pagination needs a nextUrl output");
      }
      return `PageKind::Url { next: ${path(outputs.NextURLDot)} }`;
    case "cursor": {
      const cursor = input("cursor");
      if (!cursor || !outputs.NextCursorDot) {
        throw new Error(
          "cursor pagination needs a cursor input and a nextCursor output",
        );
      }
      return `PageKind::Cursor { cursor: ${cursor}, next: ${path(
        outputs.NextCursorDot,
      )}, results: ${path(outputs.ResultsDot)} }`;
    }
    case "offsetLimit": {
      const offset = input("offset");
      const page = input("page");
      if (!offset && !page) {
        throw new Error("offsetLimit pagination needs an offset or page input");
      }
      if (!outputs.ResultsDot && !(page && outputs.NumPagesDot)) {
        throw new Error(
          "offsetLimit pagination needs a results output, or a page input with a numPages output",
        );
      }
      return `PageKind::Offset { offset: ${optional(offset)}, page: ${optional(
        page,
      )}, limit: ${optional(input("limit"))}, results: ${path(
        outputs.ResultsDot,
      )}, num_pages: ${path(outputs.NumPagesDot)} }`;
    }
    default:
      throw new Error(
        `pagination type "${pagination.Type}" is not supported by the rust target`,
      );
  }
}

function planRustOperation(operation: Operation): RustOperationPlan {
  const build: string[] = [];
  const request = operation.Request;
  const requestField = request?.Field;
  const isBodyOnly = !!request?.IsRequestBody;
  let params = "";

  if (requestField) {
    let type =
      isBodyOnly && request.RequestBody
        ? rustFieldBaseType(request.RequestBody)
        : rustType(requestField.Type);
    if (isBodyOnly && isRustOptionalField(requestField)) {
      type = `Option<${type}>`;
    }
    params += `, request: ${type}`;
  }

  const hasOperationSecurity =
    (operation.Security?.Type?.Fields ?? []).length > 0;
  if (hasOperationSecurity) {
    params += `, security: ${rustType(operation.Security.Type)}`;
  }

  let locals = 0;
  const access = (field: FieldDef) => {
    const expr = `request.${sanitizeFieldName(field.Name)}`;
    const anno = field.Annotations?.Get("param");
    const global = findRustGlobal(anno);
    if (global && anno.Hidden) {
      return `self.config.globals.${sanitizeFieldName(global.Name)}`;
    }
    if (!global || !isRustOptionalField(field)) {
      return expr;
    }

    const local = `global_${locals++}`;
    build.push(
      ["boolean", "integer", "int32", "number", "float32"].includes(
        `${field.Type?.Type}`,
      )
        ? `let ${local} = ${expr}.or(self.config.globals.${sanitizeFieldName(
            global.Name,
          )});`
        : `let ${local} = ${expr}.clone().or_else(|| self.config.globals.${sanitizeFieldName(
            global.Name,
          )}.clone());`,
    );
    return local;
  };

  build.push(
    operation.Servers?.Servers?.length > 0
      ? `let base_url = server_url.unwrap_or(${rustStringLiteral(
          rustDefaultServerURL(operation.Servers),
        )});`
      : `let base_url = server_url.unwrap_or(self.config.server_url());`,
  );

  const pathParams = request?.Params?.PathParams ?? [];
  if (pathParams.length > 0) {
    build.push(
      `let mut path = String::from(${rustStringLiteral(operation.Path)});`,
    );
    for (const param of pathParams) {
      const anno = param.Field.Annotations.Get("param");
      build.push(
        `path = path.replace(${rustStringLiteral(
          `{${anno.Name}}`,
        )}, &crate::utils::path_value(${rustStringLiteral(
          anno.Name,
        )}, &${access(param.Field)})?);`,
      );
    }
  } else {
    build.push(`let path = ${rustStringLiteral(operation.Path)};`);
  }

  build.push(
    `let url = format!("{}{}", base_url.trim_end_matches('/'), path);`,
    `#[allow(unused_mut)]`,
    `let mut req = self.config.client.request(reqwest::Method::${operation.Method.toUpperCase()}, url);`,
  );

  const queryParams = request?.Params?.QueryParams ?? [];
  if (queryParams.length > 0) {
    build.push(`let mut query: Vec<(String, String)> = Vec::new();`);
    for (const param of queryParams) {
      const anno = param.Field.Annotations.Get("param");
      const name = rustStringLiteral(anno.Name);
      const value = access(param.Field);

      if (`${anno.Serialization}` === "json") {
        build.push(
          `crate::utils::push_form_json(&mut query, ${name}, &${value})?;`,
        );
        continue;
      }
      if (anno.Serialization) {
        throw new Error(
          `query parameter "${anno.Name}" uses a serialization the rust target does not support yet`,
        );
      }

      switch (`${anno.Style}`) {
        case "form":
          build.push(
            `crate::utils::push_query(&mut query, ${name}, &${value}, ${
              anno.Explode ? "true" : "false"
            })?;`,
          );
          break;
        case "pipeDelimited":
        case "spaceDelimited":
          build.push(
            anno.Explode
              ? `crate::utils::push_query(&mut query, ${name}, &${value}, true)?;`
              : `crate::utils::push_delimited(&mut query, ${name}, &${value}, ${
                  `${anno.Style}` === "pipeDelimited" ? `"|"` : `" "`
                })?;`,
          );
          break;
        case "deepObject":
          build.push(
            `crate::utils::push_deep_object(&mut query, ${name}, &${value})?;`,
          );
          break;
        default:
          throw new Error(
            `query parameter "${anno.Name}" uses a serialization style the rust target does not support yet`,
          );
      }
    }
    build.push(`req = req.query(&query);`);
  }

  for (const param of request?.Params?.HeaderParams ?? []) {
    const anno = param.Field.Annotations.Get("param");
    build.push(
      `if let Some(value) = crate::utils::header_value(&${access(
        param.Field,
      )})? {`,
      `    req = req.header(${rustStringLiteral(anno.Name)}, value);`,
      `}`,
    );
  }

  const bodyField = request?.RequestBody;
  if (bodyField) {
    const mediaType = bodyField.Annotations?.Get("request")?.MediaType ?? "";
    const expr = isBodyOnly ? "request" : access(bodyField);
    const base = `${mediaType}`.split(";")[0].trim().toLowerCase();
    let send: string[];

    if (isRustJSONMediaType(mediaType)) {
      send = [
        base === "application/json"
          ? `req = req.json(body);`
          : `req = req.header("Content-Type", ${rustStringLiteral(
              mediaType,
            )}).json(body);`,
      ];
    } else if (base === "multipart/form-data") {
      send = templateRustMultipartBody(bodyField);
    } else if (base === "application/x-www-form-urlencoded") {
      send = templateRustFormBody(bodyField);
    } else if (isRustBinaryField(bodyField)) {
      send = [
        `req = req.header("Content-Type", ${rustStringLiteral(
          base.includes("*") ? "application/octet-stream" : mediaType,
        )}).body(body.clone());`,
      ];
    } else if (
      base.startsWith("text/") &&
      `${bodyField.Type.Type}` === "string"
    ) {
      send = [
        `req = req.header("Content-Type", ${rustStringLiteral(
          mediaType,
        )}).body(body.clone());`,
      ];
    } else {
      throw new Error(
        `request content type "${mediaType}" is not supported by the rust target yet`,
      );
    }

    if (isRustOptionalField(bodyField)) {
      build.push(
        `if let Some(body) = &${expr} {`,
        ...send.map((line) => `    ${line}`),
        `}`,
      );
    } else {
      build.push(
        `{`,
        `    let body = &${expr};`,
        ...send.map((line) => `    ${line}`),
        `}`,
      );
    }
  }

  const content = findRustSuccessContent(operation);
  let returnType = "()";
  let reader = "crate::utils::read_empty(res)";
  let isJSON = false;

  if (content) {
    switch (`${content.SerializationMethod}`) {
      case "json":
        returnType = rustType(content.Content.Type);
        reader = "crate::utils::read_json(res)";
        isJSON = true;
        if (hasRustEmptySuccess(operation)) {
          returnType = `Option<${returnType}>`;
          reader = "crate::utils::read_json_optional(res)";
          isJSON = false;
        }
        break;
      case "string":
        returnType = "String";
        reader = "crate::utils::read_text(res)";
        break;
      case "raw":
        returnType = "Vec<u8>";
        reader = "crate::utils::read_bytes(res)";
        break;
      case "eventstream":
        returnType = `crate::stream::EventStream<${rustType(
          content.Content.Type.ItemType ?? content.Content.Type,
        )}>`;
        reader = `crate::stream::read_events(res, ${
          content.SSESentinel
            ? `Some(${rustStringLiteral(content.SSESentinel)})`
            : "None"
        })`;
        break;
      case "jsonl":
        returnType = `crate::stream::EventStream<${rustType(
          content.Content.Type.ItemType ?? content.Content.Type,
        )}>`;
        reader = "crate::stream::read_json_lines(res)";
        break;
      default:
        throw new Error(
          `response content type "${content.ContentType}" is not supported by the rust target yet`,
        );
    }
    build.push(
      `req = req.header("Accept", ${rustStringLiteral(content.ContentType)});`,
    );
  }

  if (hasOperationSecurity) {
    build.push(
      `{`,
      `    let security = &security;`,
      `    let mut authorized = false;`,
      ...templateRustSecurity(operation.Security, "    ").split("\n"),
      `}`,
    );
  }

  const errors = rustErrorMappings(operation)
    .map(
      (mapping) =>
        `(&[${mapping.codes
          .map((code) => rustStringLiteral(code))
          .join(", ")}], crate::errors::${mapping.error.Decoder})`,
    )
    .join(", ");

  build.push(
    `const ERRORS: &[crate::errors::ErrorMapping] = &[${errors}];`,
    `let op = OperationContext {`,
    `    id: ${rustStringLiteral(operation.OriginalID || operation.ID)},`,
    `    server_url: base_url.to_string(),`,
    `    retries: ${templateRustRetries(operation)},`,
    `    timeout: ${
      operation.Extensions?.Timeout > 0
        ? `Some(std::time::Duration::from_millis(${Math.round(
            operation.Extensions.Timeout,
          )}))`
        : "None"
    },`,
    `    errors: ERRORS,`,
    `    uses_user_agent_header: ${
      operation.UsesUserAgentHeader ? "true" : "false"
    },`,
    `    skip_global_security: ${
      hasOperationSecurity || !operation.GlobalSecurity ? "true" : "false"
    },`,
    `    security_fields: ${
      operation.HoistedSecurityConfig &&
      !operation.HoistedSecurityConfig.Equivalent
        ? `Some(&[${(operation.HoistedSecurityConfig.Fields ?? [])
            .map((field) => rustStringLiteral(field.Name))
            .join(", ")}])`
        : "None"
    },`,
    `};`,
  );

  const plan: RustOperationPlan = { params, build, returnType, reader };

  const pagination = operation.Extensions?.Pagination;
  if (pagination && isJSON) {
    try {
      plan.pagination = templateRustPagination(operation);
    } catch (e) {
      logger().Warn(
        `operation "${operation.OriginalID || operation.ID}": ${
          e instanceof Error ? e.message : e
        }; no page iterator is generated`,
      );
    }
  }

  return plan;
}

function templateRustOperation(
  operation: Operation,
  takenNames: Set<string>,
): string {
  let plan: RustOperationPlan;

  try {
    plan = planRustOperation(operation);
  } catch (e) {
    logger().Warn(
      `skipping operation "${operation.OriginalID || operation.ID}": ${
        e instanceof Error ? e.message : e
      }`,
    );
    return "";
  }

  const name = rustOperationMethodName(operation);
  const bare = name.replace(/^r#/, "");
  const docs = rustDocComment(operation.Comments, "    ");
  const indent = (lines: string[]) =>
    lines.map((line) => `        ${line}\n`).join("");
  const args = ["server_url"];
  if (plan.params.includes("request:")) {
    args.push("request");
  }
  if (plan.params.includes("security:")) {
    args.push("security");
  }

  let builder = `${bare.replace(/_+$/, "")}_request`;
  while (takenNames.has(builder)) {
    builder = `${builder}_builder`;
  }

  let callType = `Call<${plan.returnType}>`;
  let pagination = "()";
  if (plan.pagination) {
    callType = `Call<${plan.returnType}, Paginated>`;
    pagination = `Paginated { kind: ${plan.pagination} }`;
  }

  return (
    `    #[allow(unused_variables, unused_mut, unused_assignments)]\n    fn ${builder}(&self, server_url: Option<&str>${
      plan.params
    }) -> PreparedRequest {\n${indent(plan.build)}${indent([
      `Ok((op, req))`,
    ])}    }\n\n` +
    `${docs}    pub fn ${name}(&self${plan.params}) -> ${callType} {\n${indent([
      `let this = self.clone();`,
      `Call::new(`,
      `    self.config.clone(),`,
      `    Box::new(move |server_url: Option<&str>| this.${builder}(${args.join(
        ", ",
      )})),`,
      `    |res| Box::pin(${plan.reader}),`,
      `    ${pagination},`,
      `)`,
    ])}    }\n`
  );
}

function hasRustPagination(sdk: SDK): boolean {
  return (
    (sdk.Operations ?? []).some((operation) => {
      try {
        return !!planRustOperation(operation).pagination;
      } catch (e) {
        return false;
      }
    }) || (sdk.SubSDKs ?? []).some(hasRustPagination)
  );
}

function rustOperationMethodName(operation: Operation): string {
  return rustMethodName(
    operation.Extensions?.MethodNameOverride
      ? `${operation.Extensions.MethodNameOverride}${
          operation.SerializationMethodSuffix ?? ""
        }`
      : operation.ID,
  );
}

function rustDefaultServerURL(servers?: Servers): string {
  const server = (servers?.Servers ?? []).find(
    (candidate) =>
      !candidate.IsRelative && (candidate.ID ?? "") === (servers.Default ?? ""),
  );
  if (!server) {
    return "";
  }

  return (server.Variables ?? []).reduce(
    (url, variable) => url.split(`{${variable.Name}}`).join(variable.Default),
    server.URL,
  );
}
