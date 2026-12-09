// The AST reserves a response envelope name for each operation. Use it for the
// Rust enum only when more than one non-empty payload type is returned.
const rustSuccessEnums = new Map<string, RustModelItem>();

type RustResponseReader = {
  type: string;
  nullableType?: string;
  read: string;
  json: boolean;
};

function rustResponseReader(content?: ResponseBodyContent): RustResponseReader {
  if (!content?.Content) {
    return { type: "()", read: "crate::utils::read_empty(res)", json: false };
  }
  const type = content.Content.Type;
  switch (`${content.SerializationMethod}`) {
    case "json":
      return {
        type: content.Content.Nullable
          ? `Option<${rustType(type)}>`
          : rustType(type),
        nullableType: content.Content.Nullable ? rustType(type) : undefined,
        read: "crate::utils::read_json(res, page)",
        json: true,
      };
    case "string":
      return {
        type: "String",
        read: "crate::utils::read_text(res)",
        json: false,
      };
    case "raw":
      return {
        type: "crate::types::Binary",
        read: "crate::utils::read_bytes(res)",
        json: false,
      };
    case "eventstream":
    case "jsonl":
      return {
        type: `crate::stream::EventStream<${rustType(type.ItemType ?? type)}>`,
        read:
          `${content.SerializationMethod}` === "jsonl"
            ? "crate::stream::read_json_lines(res)"
            : `crate::stream::read_events(res, ${
                content.SSESentinel
                  ? `Some(${rustStringLiteral(content.SSESentinel)})`
                  : "None"
              })`,
        json: false,
      };
    default:
      throw new Error(
        `response content type "${content.ContentType}" is not supported by the rust target yet`,
      );
  }
}

function rustSuccessResponse(operation: Operation) {
  type Choice = RustResponseReader & { code: string; media: string };
  const choices: Choice[] = [];
  for (const response of operation.Response?.Responses ?? []) {
    if (response.Error) continue;
    const contents = (response.Content ?? []).filter((c) => c.Content);
    for (const code of response.Code.filter(
      (c) => /^[23]/.test(c) || c === "default",
    )) {
      for (const content of contents.length ? contents : [undefined]) {
        choices.push({
          code,
          media: content?.ContentType ?? "",
          ...rustResponseReader(content),
        });
      }
    }
  }

  const first = choices[0] ?? rustResponseReader();
  const accept = Array.from(
    new Set(choices.map((c) => c.media).filter(Boolean)),
  ).join(", ");
  if (choices.every((c) => c.type === first.type && c.read === first.read)) {
    return {
      returnType: first.type,
      reader: `|res, ${first.json ? "page" : "_"}| Box::pin(${first.read})`,
      isJSON: first.json,
      accept,
    };
  }

  const nonempty = choices.filter((c) => c.media);
  const types = new Set(nonempty.map((c) => c.type));
  const hasEmpty = choices.length !== nonempty.length;
  const hasEnum = types.size > 1;
  const nullableType =
    hasEmpty && !hasEnum ? nonempty[0]?.nullableType : undefined;
  const type = operation.Response.Type;
  const returnType = hasEnum
    ? rustTypePath(type)
    : nullableType
    ? `crate::Nullable<${nullableType}>`
    : hasEmpty
    ? `Option<${nonempty[0].type}>`
    : nonempty[0].type;

  // Exact status codes take precedence over ranges, then the default response.
  const priority = (code: string) =>
    code === "default" ? 2 : /x/i.test(code) ? 1 : 0;
  const codes = Array.from(new Set(choices.map((c) => c.code))).sort(
    (a, b) => priority(a) - priority(b),
  );
  const arms: string[] = [];
  const variants: string[] = [];
  for (const code of codes) {
    const cases = choices.filter((c) => c.code === code);
    // Prefer exact media types, then type/*, then */*.
    const specificity = (c: Choice) =>
      c.media === "*/*" ? 0 : c.media.endsWith("/*") ? 1 : 2;
    cases.sort((a, b) => specificity(b) - specificity(a));
    const used = new Set<string>();
    const readers = cases.map((c) => {
      const media = c.media.split(";")[0].trim();
      const base = `Status${code === "default" ? "Default" : code}${
        cases.length > 1 ? sanitizeClassName(media) : ""
      }`;
      let variant = base;
      for (let i = 2; used.has(variant); i++) variant = `${base}${i}`;
      used.add(variant);
      let read = `${c.read}.await`;
      if (hasEnum) {
        variants.push(c.media ? `${variant}(${c.type}),` : `${variant},`);
        read = c.media
          ? `${read}.map(${returnType}::${variant})`
          : `Ok(${returnType}::${variant})`;
      } else if (nullableType) {
        if (!c.media) read = "Ok(crate::Nullable::Undefined)";
      } else if (hasEmpty) {
        read = c.media ? `${read}.map(Some)` : "Ok(None)";
      }
      return cases.length === 1
        ? read
        : `if crate::utils::matches_media_type(&res, ${rustStringLiteral(
            media,
          )}) { ${read} }`;
    });
    const result =
      cases.length === 1
        ? readers[0]
        : readers.join(" else ") +
          " else { Err(crate::utils::unexpected_response(&res)) }";
    const pattern =
      code === "default"
        ? "_"
        : /xx$/i.test(code)
        ? `${code[0]}00..=${code[0]}99`
        : code;
    arms.push(`${pattern} => { ${result} },`);
  }
  if (!codes.includes("default")) {
    arms.push("_ => Err(crate::utils::unexpected_response(&res)),");
  }
  if (hasEnum) {
    rustSuccessEnums.set(returnType, {
      Path: returnType,
      Module: rustScopeModule(type.Scope),
      Items: [
        `/// The documented success responses of this operation.\n#[derive(Debug)]\n#[non_exhaustive]\npub enum ${rustTypeName(
          type,
        )} {\n${variants.join("\n")}\n}\n`,
      ],
    });
  }

  return {
    returnType,
    reader: `|res, ${
      choices.some((c) => c.json) ? "page" : "_"
    }| Box::pin(async move { match res.status().as_u16() {\n${arms.join(
      "\n",
    )}\n} })`,
    isJSON: !hasEmpty && nonempty.every((c) => c.json),
    accept,
  };
}
