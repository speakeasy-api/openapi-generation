const CURSOR_ELEMENT_ACCESSORS: Record<string, string> = {
  string: "GetString",
  integer: "GetInt64",
  int32: "GetInt32",
  number: "GetDouble",
  float32: "GetSingle",
  boolean: "GetBoolean",
};

function paginationCursorField(op: Operation): FieldDef | undefined {
  const pagination = op.Extensions?.Pagination;
  const cursorInput = pagination?.Inputs
    ? getPaginationInput(pagination, "cursor")
    : undefined;
  if (!cursorInput) return undefined;

  for (const field of op.Request?.Field?.Type?.Fields ?? []) {
    if (field.Name === cursorInput.Name) return field;
    const nested = field.Type?.Fields?.find((f) => f.Name === cursorInput.Name);
    if (nested) return nested;
  }
  return undefined;
}

function contractReadCursorType(op: Operation): TypeDef | undefined {
  const cursorField = paginationCursorField(op);
  if (!cursorField) return undefined;
  return CURSOR_ELEMENT_ACCESSORS[cursorField.Type.Type.toString()]
    ? undefined
    : cursorField.Type;
}

function nullCheckedCursor(
  cursorType: string,
  nullableType: string,
  read: string,
): string {
  return `${nullableType} nextCursorOrNull = __nextCursorEl.ValueKind == global::System.Text.Json.JsonValueKind.Null ? (${nullableType})null : ${read};
    if (nextCursorOrNull == null)
    {
        return null;
    }
    ${cursorType} nextCursor = (${cursorType})nextCursorOrNull;`;
}

// @ts-ignore
function templateCursorExtraction(op: Operation): string {
  const cursorField = paginationCursorField(op);
  if (!cursorField) return "";

  const accessor = CURSOR_ELEMENT_ACCESSORS[cursorField.Type.Type.toString()];
  if (!accessor) {
    const cursorType = registeredJsonContextType(cursorField.Type);
    return nullCheckedCursor(
      cursorType,
      `${cursorType}?`,
      `global::System.Text.Json.JsonSerializer.Deserialize(__nextCursorEl, ${jsonTypeInfoRef(
        cursorField.Type,
      )})`,
    );
  }

  const cursorType = sanitizeType(cursorField.Type, false);
  const read = `__nextCursorEl.${accessor}()`;
  if (cursorType === "string") {
    return `var nextCursor = ${read};
    if (string.IsNullOrWhiteSpace(nextCursor))
    {
        return null;
    }`;
  }
  if (canFieldBeNull(cursorField)) {
    const nullableType = `${cursorType}${
      cursorField.Optional || cursorField.Nullable ? "?" : ""
    }`;
    return nullCheckedCursor(cursorType, nullableType, read);
  }
  return `var nextCursor = ${read};`;
}

unregisterTemplateFunc("templateCursorExtraction");
registerTemplateFunc("templateCursorExtraction", templateCursorExtraction);
