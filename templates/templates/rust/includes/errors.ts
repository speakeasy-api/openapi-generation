type RustErrorType = {
  Variant: string;
  Type: string;
  Decoder: string;
};

let rustErrorTypes: Map<string, RustErrorType> | undefined;

function isRustErrorResponse(
  response: SubResponse,
  hasSuccess: boolean,
): boolean {
  if (response.Error) {
    return true;
  }

  return response.Code.every(
    (code) => /^[45]/.test(code) || (hasSuccess && code === "default"),
  );
}

function rustErrorMappings(
  operation: Operation,
): { codes: string[]; error: RustErrorType }[] {
  const responses = operation.Response?.Responses ?? [];
  const hasSuccess = responses.some((response) =>
    response.Code.some((code) => /^2/.test(code)),
  );
  const mappings: { codes: string[]; error: RustErrorType }[] = [];

  for (const response of responses) {
    if (!isRustErrorResponse(response, hasSuccess)) {
      continue;
    }

    const content = (response.Content ?? []).find(
      (c) =>
        `${c.SerializationMethod}` === "json" &&
        ["class", "error", "union"].includes(`${c.Content?.Type?.Type}`),
    );
    if (!content) {
      continue;
    }

    mappings.push({
      codes: response.Code,
      error: registerRustErrorType(content.Content.Type),
    });
  }

  return mappings;
}

function registerRustErrorType(typeDef: TypeDef): RustErrorType {
  if (!rustErrorTypes) {
    rustErrorTypes = new Map();
  }

  const path = rustTypePath(typeDef);
  const existing = rustErrorTypes.get(path);
  if (existing) {
    return existing;
  }

  const taken = new Set(
    Array.from(rustErrorTypes.values()).map((e) => e.Variant),
  );
  let variant = rustTypeName(typeDef);
  for (let i = 2; taken.has(variant); i++) {
    variant = `${rustTypeName(typeDef)}${i}`;
  }

  const error = {
    Variant: variant,
    Type: path,
    Decoder: `decode_${caser().ToSnake(variant)}`,
  };
  rustErrorTypes.set(path, error);

  return error;
}

function getRustErrorTypes(): RustErrorType[] {
  return Array.from(rustErrorTypes?.values() ?? []);
}
