type RustErrorType = {
  Variant: string;
  Type: string;
  Decoder: string;
};

let rustErrorTypes: Map<string, RustErrorType> | undefined;

function rustErrorMappings(
  operation: Operation,
): { codes: string[]; error: RustErrorType }[] {
  const responses = operation.Response?.Responses ?? [];
  const mappings: { codes: string[]; error: RustErrorType }[] = [];

  for (const response of responses) {
    const codes = response.Error
      ? response.Code
      : response.Code.filter(
          (code) => /^[45]/.test(code) || code === "default",
        );
    if (!codes.length) {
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
      codes,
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
