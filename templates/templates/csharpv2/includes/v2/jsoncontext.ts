function getJsonContextBucketPrefix(
  outputLocation: string,
  modelNamespace: string = "",
): string {
  const prefix = outputLocation
    ? getJsonContextBucketPrefixes().get(outputLocation) ??
      fullPathBucketPrefix(outputLocation)
    : "";
  return prefix || modelNamespace.split(".").pop() || getScopePath("models");
}

function leafBucketPrefix(outputLocation: string): string {
  const lastSegment = outputLocation.split("/").pop();
  return lastSegment ? sanitizeClassName(lastSegment) : "";
}

function fullPathBucketPrefix(outputLocation: string): string {
  return sanitizeClassName(outputLocation.split("/").filter(Boolean).join(" "));
}

// Scalars and object-value leaf types register under their bare .NET name, which a
// model's `<bucket prefix><class>` name can spell out (`Date` + `Time`).
let _reservedJsonTypeInfoNames: Set<string> | undefined;
function reservedJsonTypeInfoNames(): Set<string> {
  _reservedJsonTypeInfoNames ??= new Set([
    ...[
      ...Object.keys(PRIMITIVE_ALIAS_TO_NET),
      "global::System.DateTime",
      "global::System.DateOnly",
      "global::System.Numerics.BigInteger",
      "global::NodaTime.LocalDate",
      "byte[]",
    ].map((raw) => scalarJsonTypeInfoName(raw)),
    ...OBJECT_VALUE_LEAF_TYPES.map((leaf) => leaf.Name),
  ]);
  return _reservedJsonTypeInfoNames;
}

interface ModelJsonTypeInfoCandidate {
  Name: string;
  Qualified: string;
}

// Keyed by CLR type.
let _modelJsonTypeInfoNames: Map<string, string> | undefined;
let _modelJsonTypeInfoCandidates:
  | Map<string, ModelJsonTypeInfoCandidate>
  | undefined;
const MODEL_CANDIDATE_MARKER = "\u0000";

function modelJsonTypeInfoName(typeDef: TypeDef, suffix: string = ""): string {
  const key = csharpTypeForJsonContext(typeDef);
  if (_modelJsonTypeInfoCandidates) {
    if (!_modelJsonTypeInfoCandidates.has(key)) {
      _modelJsonTypeInfoCandidates.set(
        key,
        modelJsonTypeInfoCandidate(typeDef, suffix),
      );
    }
    return `${MODEL_CANDIDATE_MARKER}${key}`;
  }
  return (
    modelJsonTypeInfoNames().get(key) ??
    modelJsonTypeInfoCandidate(typeDef, suffix).Name
  );
}

function modelJsonTypeInfoCandidate(
  typeDef: TypeDef,
  suffix: string,
): ModelJsonTypeInfoCandidate {
  const className = `${sanitizeClassName(typeDef.Name)}${suffix}`;
  const qualified = [
    ...getSDKNamespace().split("."),
    ...(typeDef.OutputLocation ?? "").split("/"),
  ];
  return {
    Name: `${getJsonContextBucketPrefix(typeDef.OutputLocation)}${className}`,
    Qualified: `${sanitizeClassName(
      qualified.filter(Boolean).join(" "),
    )}${className}`,
  };
}

// A model keeps its `<bucket prefix><class>` name unless a scalar, framework or
// collection registration or another model uses it; it then takes its SDK
// namespace and full output location, and a counter if that is still taken.
function modelJsonTypeInfoNames(): Map<string, string> {
  if (_modelJsonTypeInfoNames) return _modelJsonTypeInfoNames;
  const candidates = new Map<string, ModelJsonTypeInfoCandidate>();
  let registrations: { Type: string; Name: string }[];
  const recursiveComputed = context.RecursiveComputed;
  context.RecursiveComputed = {};
  _modelJsonTypeInfoCandidates = candidates;
  try {
    registrations = collectJsonContextRegistrations();
  } finally {
    _modelJsonTypeInfoCandidates = undefined;
    context.RecursiveComputed = recursiveComputed;
  }

  const taken = new Set(reservedJsonTypeInfoNames());
  for (const ref of registrations) {
    if (!ref.Name.startsWith(MODEL_CANDIDATE_MARKER)) taken.add(ref.Name);
  }
  const candidateCounts = new Map<string, number>();
  for (const { Name } of candidates.values()) {
    candidateCounts.set(Name, (candidateCounts.get(Name) ?? 0) + 1);
  }

  const names = new Map<string, string>();
  const fallbacks: [string, ModelJsonTypeInfoCandidate][] = [];
  for (const [key, candidate] of candidates) {
    if (
      !taken.has(candidate.Name) &&
      candidateCounts.get(candidate.Name) === 1
    ) {
      names.set(key, candidate.Name);
    } else {
      fallbacks.push([key, candidate]);
    }
  }
  for (const name of names.values()) taken.add(name);
  for (const [key, { Qualified }] of fallbacks) {
    let name = Qualified;
    for (let i = 2; taken.has(name); i++) name = `${Qualified}${i}`;
    taken.add(name);
    names.set(key, name);
  }
  _modelJsonTypeInfoNames = names;
  return names;
}

// Every JsonTypeInfo name shares the JSON context class, so output locations
// whose last segment sanitizes to the same prefix fall back to their full path.
let _jsonContextBucketPrefixes: Map<string, string> | undefined;
function getJsonContextBucketPrefixes(): Map<string, string> {
  if (_jsonContextBucketPrefixes) return _jsonContextBucketPrefixes;

  const locationsByLeaf = new Map<string, string[]>();
  for (const [outputLocation] of sequencedMapEntries(
    context.Global.AST.BucketedTypes,
  )) {
    if (!outputLocation) continue;
    const leaf = leafBucketPrefix(outputLocation);
    if (!leaf) continue;
    const locations = locationsByLeaf.get(leaf) ?? [];
    locations.push(outputLocation);
    locationsByLeaf.set(leaf, locations);
  }

  const prefixes = new Map<string, string>();
  for (const [leaf, locations] of locationsByLeaf) {
    for (const outputLocation of locations) {
      prefixes.set(
        outputLocation,
        locations.length > 1 ? fullPathBucketPrefix(outputLocation) : leaf,
      );
    }
  }
  _jsonContextBucketPrefixes = prefixes;
  return prefixes;
}

function getJsonContextClassName(): string {
  return `${getJsonContextBucketPrefix("")}JsonContext`;
}

function isJsonMember(field: FieldDef): boolean {
  return !getJsonAnnotation(field)?.Ignore || field.IsAdditionalProperties;
}

// Wrappers discovered transitively whose default names collide across namespaces
// (List<Foo.Pet>, List<Bar.Pet>) raise SYSLIB1031. Collects them as explicit
// entries with a TypeInfoPropertyName.
function collectJsonContextDeps(
  typeDef: TypeDef,
  deps: Map<string, { Type: string; Name: string }>,
  visited: Set<string>,
): void {
  const id = `${typeDef.OutputLocation ?? ""}::${typeDef.Name}`;
  if (visited.has(id) || typeDef.Truncated) return;
  visited.add(id);

  const visit = (typeRef: TypeDef) => {
    const t = recordCollectionWrappers(typeRef, deps);
    if (t) collectJsonContextDeps(t, deps, visited);
  };

  for (const field of typeDef.Fields ?? []) {
    if (!isJsonMember(field)) continue;
    visit(field.Type);
    recordFieldWrapperTypes(field, deps);
  }
  for (const assoc of typeDef.AssociatedTypes ?? []) visit(assoc);

  // The source generator does not walk a type that carries a [JsonConverter], so
  // union variants are registered explicitly.
  collectUnionVariantTypes(typeDef, deps);
}

function collectJsonContextShapeCollisions(
  shape: TypeDef,
  deps: Map<string, { Type: string; Name: string }>,
): void {
  const element = recordCollectionWrappers(shape, deps);
  if (!element) return;
  recordCollidingType(
    csharpTypeForJsonContext(element).replaceAll("global::", ""),
    jsonTypeInfoName(element),
    deps,
  );

  const { visited } = jsonContextCollisionState(deps);
  const id = `${element.OutputLocation ?? ""}::${element.Name}`;
  if (visited.has(id) || element.Truncated) return;
  visited.add(id);

  for (const field of element.Fields ?? []) {
    if (!isJsonMember(field)) continue;
    collectJsonContextShapeCollisions(field.Type, deps);
    recordFieldWrapperTypes(field, deps);
  }
  for (const assoc of element.AssociatedTypes ?? []) {
    collectJsonContextShapeCollisions(assoc, deps);
  }
}

function jsonContextElement(t: TypeDef | undefined): TypeDef | undefined {
  while (t?.Type?.toString() === "array" || t?.Type?.toString() === "map") {
    t = t.ItemType;
  }
  return t && SERIALIZABLE_TYPES.includes(t.Type?.toString() ?? "")
    ? t
    : undefined;
}

function recordCollectionWrappers(
  t: TypeDef,
  deps: Map<string, { Type: string; Name: string }>,
): TypeDef | undefined {
  const element = jsonContextElement(t);
  if (!element) return undefined;
  for (; t !== element; t = t.ItemType) {
    recordCollidingContextType(
      csharpTypeForJsonContext(t).replaceAll("global::", ""),
      deps,
    );
    if (t.ContainsNull && isValueType(t.ItemType)) {
      recordCollidingContextType(
        `${csharpTypeForJsonContext(t.ItemType).replaceAll("global::", "")}?`,
        deps,
      );
    }
  }
  return element;
}

function recordFieldWrapperTypes(
  field: FieldDef,
  deps: Map<string, { Type: string; Name: string }>,
): void {
  if (!jsonContextElement(field.Type)) return;
  const fieldType = csharpTypeForJsonContext(field.Type).replaceAll(
    "global::",
    "",
  );
  const nullableValue =
    field.Type.Type?.toString() === "enum" &&
    isValueType(field.Type) &&
    (field.Nullable || (!field.Const && field.Optional));
  const valueType = nullableValue ? `${fieldType}?` : fieldType;
  if (nullableValue) recordCollidingContextType(valueType, deps);
  if (needsOptionalNullableWrapper(field)) {
    recordCollidingContextType(
      `${getModelNamespace("")}.OptionalNullable<${valueType}>`,
      deps,
    );
  }
}

function recordCollidingContextType(
  type: string,
  deps: Map<string, { Type: string; Name: string }>,
): void {
  recordCollidingType(type, jsonTypeInfoNameForContextType(type), deps);
}

const jsonContextCollisionStates = new WeakMap<
  Map<string, { Type: string; Name: string }>,
  { groups: Map<string, Map<string, string>>; visited: Set<string> }
>();

function jsonContextCollisionState(
  deps: Map<string, { Type: string; Name: string }>,
): { groups: Map<string, Map<string, string>>; visited: Set<string> } {
  let state = jsonContextCollisionStates.get(deps);
  if (!state) {
    state = { groups: new Map(), visited: new Set() };
    jsonContextCollisionStates.set(deps, state);
  }
  return state;
}

function recordCollidingType(
  type: string,
  name: string,
  deps: Map<string, { Type: string; Name: string }>,
): void {
  const { groups } = jsonContextCollisionState(deps);
  const key = type.replace(/[\w.]+\.(\w+)/g, "$1");
  const group = groups.get(key) ?? new Map<string, string>();
  groups.set(key, group);
  group.set(type, name);
  if (group.size < 2) return;
  for (const [groupType, groupName] of group) {
    if (!deps.has(groupType)) {
      deps.set(groupType, { Type: groupType, Name: groupName });
    }
  }
}

// Union converter factories call `options.GetTypeInfo` for each variant, which throws
// NotSupportedException for an undeclared collection. Scalar variants are registered
// too: a scalar that no model property uses is not reachable otherwise.
function collectUnionVariantTypes(
  typeDef: TypeDef,
  deps: Map<string, { Type: string; Name: string }>,
): void {
  if (typeDef.Type?.toString() !== "union") return;
  const variants: TypeDef[] = [];
  if (typeDef.Discriminator?.Mapping) {
    for (const m of typeDef.Discriminator.Mapping) variants.push(m.Type);
  } else {
    for (const at of typeDef.AssociatedTypes ?? []) variants.push(at);
  }
  for (const v of variants) {
    const kind = v.Type?.toString() ?? "";
    // Event-stream variants are read by the SSE reader, not by the converter.
    if (!SERIALIZABLE_TYPES.includes(kind) && kind !== "event-stream") {
      const cs = csharpTypeForJsonContext(v).replaceAll("global::", "");
      if (!deps.has(cs)) deps.set(cs, { Type: cs, Name: jsonTypeInfoName(v) });
    }
    let t = v;
    while (
      t &&
      (t.Type?.toString() === "array" || t.Type?.toString() === "map")
    ) {
      const cs = csharpTypeForJsonContext(t).replaceAll("global::", "");
      const name = jsonTypeInfoName(t);
      if (!deps.has(cs)) deps.set(cs, { Type: cs, Name: name });
      t = t.ItemType;
    }
  }
}

function collectFormJsonContextTypes(
  typeDef: TypeDef,
  deps: Map<string, { Type: string; Name: string }>,
  visited: Set<string>,
): void {
  const id = `${typeDef.OutputLocation ?? ""}::${typeDef.Name}`;
  if (visited.has(id) || typeDef.Truncated) return;
  visited.add(id);

  for (const field of typeDef.Fields ?? []) {
    const formAnnotation = getFormAnnotation(field);
    const multipartAnnotation = getMultipartFormAnnotation(field);
    if (
      (formAnnotation?.JSON || multipartAnnotation?.JSON) &&
      !SERIALIZABLE_TYPES.includes(field.Type.Type?.toString() ?? "")
    ) {
      const type = csharpTypeForJsonContext(field.Type);
      if (!deps.has(type)) {
        deps.set(type, {
          Type: type,
          Name: jsonTypeInfoName(field.Type),
        });
      }
    }

    if (SERIALIZABLE_TYPES.includes(field.Type.Type?.toString() ?? "")) {
      collectFormJsonContextTypes(field.Type, deps, visited);
    }
  }
}

// Walks operation request-body, JSON-encoded parameter and response-variant
// TypeDefs that are serialized as JSON, collecting primitive / array / map /
// empty-location shapes that don't otherwise live in BucketedTypes.
function collectOperationJsonShapes(
  sdk: SDK,
  deps: Map<string, { Type: string; Name: string }>,
): void {
  const visited = new Set<string>();
  for (const typeDef of collectOperationJsonTypeDefs(sdk)) {
    recordOperationShape(typeDef, deps, visited);
  }
}

function collectOperationJsonTypeDefs(
  sdk: SDK,
  typeDefs: TypeDef[] = [],
): TypeDef[] {
  for (const op of sdk.Operations ?? []) {
    if (
      `${op.SerializationMethod ?? ""}` === "json" &&
      op.Request?.RequestBody?.Type
    ) {
      typeDefs.push(op.Request.RequestBody.Type);
    }
    for (const field of op.Request?.Field?.Type?.Fields ?? []) {
      if (getParamAnnotation(field)?.Serialization === "json") {
        typeDefs.push(field.Type);
      }
    }
    const cursorType = contractReadCursorType(op);
    if (cursorType) typeDefs.push(cursorType);
    for (const response of op.Response?.Responses ?? []) {
      for (const content of response.Content ?? []) {
        const method = `${content.SerializationMethod ?? ""}`;
        if (method === "json" && content.Content?.Type) {
          typeDefs.push(content.Content.Type);
        } else if (
          method === "eventstream" &&
          content.Content?.Type?.ItemType
        ) {
          typeDefs.push(content.Content.Type.ItemType);
        }
      }
    }
  }
  for (const subSDK of sdk.SubSDKs ?? []) {
    collectOperationJsonTypeDefs(subSDK, typeDefs);
  }
  return typeDefs;
}

function recordOperationShape(
  typeDef: TypeDef,
  deps: Map<string, { Type: string; Name: string }>,
  visited: Set<string>,
): void {
  if (!typeDef) return;
  // Keyed by C# type: TypeDef.Name is empty for collection wrappers.
  const id = csharpTypeForJsonContext(typeDef);
  if (visited.has(id)) return;
  visited.add(id);

  const kind = typeDef.Type?.toString() ?? "";

  const record = () => {
    const csharpType = csharpTypeForJsonContext(typeDef);
    deps.set(csharpType, {
      Type: csharpType,
      Name: jsonTypeInfoName(typeDef),
    });
    collectJsonContextShapeCollisions(typeDef, deps);
  };

  // The main loop registers named types; walk their fields for nested shapes.
  if (
    kind === "class" ||
    kind === "enum" ||
    kind === "union" ||
    kind === "error"
  ) {
    if (!typeDef.OutputLocation) {
      record();
    }
    for (const field of typeDef.Fields ?? []) {
      if (!isJsonMember(field)) continue;
      recordOperationShape(field.Type, deps, visited);
    }
    return;
  }

  if (kind === "array" || kind === "map") {
    record();
    if (typeDef.ItemType) {
      recordOperationShape(typeDef.ItemType, deps, visited);
    }
    return;
  }

  // Primitive scalar (string, long, decimal, bool, BigInteger, DateTime, …).
  record();
}

let _nullablyReferencedUnions: Set<string> | undefined;

function unionReferenceKey(typeDef: TypeDef): string {
  return `${typeDef.OutputLocation ?? ""}::${typeDef.Name}`;
}

function nullablyReferencedUnions(): Set<string> {
  if (_nullablyReferencedUnions) return _nullablyReferencedUnions;
  const unions = new Set<string>();
  const visited = new Set<string>();
  const visit = (typeDef: TypeDef | undefined, nullable = false) => {
    if (!typeDef) return;
    const kind = typeDef.Type?.toString() ?? "";
    if (kind === "union" && (nullable || typeDef.IsNullableUnion)) {
      unions.add(unionReferenceKey(typeDef));
    }
    if (typeDef.Name) {
      const key = `${kind}::${unionReferenceKey(typeDef)}`;
      if (visited.has(key)) return;
      visited.add(key);
    }
    for (const field of typeDef.Fields ?? []) visit(field.Type, field.Nullable);
    for (const assoc of typeDef.AssociatedTypes ?? []) visit(assoc);
    visit(typeDef.ItemType, typeDef.ContainsNull);
  };
  forEachBucketedJsonType((typeDef) => visit(typeDef));
  collectOperationJsonTypeDefs(context.Global.AST.MainSDK).forEach((typeDef) =>
    visit(typeDef),
  );
  _nullablyReferencedUnions = unions;
  return unions;
}

function isNullableUnion(typeDef: TypeDef): boolean {
  return (
    typeDef.IsNullableUnion ||
    nullablyReferencedUnions().has(unionReferenceKey(typeDef))
  );
}
registerTemplateFunc("isNullableUnion", isNullableUnion);

function getObjectJsonConverterType(): string {
  return `global::${getJsonContextNamespace()}.ObjectJsonConverter`;
}

// Baked into the context's `.Default` options and mirrored in
// JsonOptions.SerializerOptions, so both resolve property converters alike.
function getJsonContextConverters(): string[] {
  const utilsNs = getScopeNamespace("utils", true);
  return [
    getObjectJsonConverterType(),
    `global::${utilsNs}.BigIntegerJsonConverterFactory`,
    `global::${utilsNs}.DecimalJsonConverterFactory`,
    `global::${utilsNs}.DateTimeJsonConverterFactory`,
    ...(requiresNodatime()
      ? [`global::${utilsNs}.LocalDateJsonConverter`]
      : []),
  ];
}

// Reads numbers sent as JSON strings, as v1 (Newtonsoft) does: some APIs send
// int64 values as strings to avoid precision loss in JavaScript clients.
const JSON_NUMBER_HANDLING = "AllowReadingFromString";

function uniqueByType<T extends { Type: string }>(refs: T[]): T[] {
  const seen = new Set<string>();
  return refs.filter((ref) => {
    const type = ref.Type.replaceAll("global::", "");
    if (seen.has(type)) return false;
    seen.add(type);
    return true;
  });
}

function forEachBucketedJsonType(visit: (typeDef: TypeDef) => void): void {
  for (const [, buckets] of sequencedMapEntries(
    context.Global.AST.BucketedTypes,
  )) {
    for (const [, typeDefs] of sequencedMapEntries(buckets)) {
      for (const typeDef of typeDefs) {
        if (SERIALIZABLE_TYPES.includes(typeDef.Type?.toString() ?? "")) {
          visit(typeDef);
        }
      }
    }
  }
}

// Operation request wrappers, response envelopes, security containers and the
// HTTP metadata envelopes hold are never read or written as JSON, unless a JSON
// payload also reaches them.
function collectNonJsonTypes(): Set<string> {
  const definitions = new Map<string, TypeDef>();
  const candidates = new Set<string>();
  forEachBucketedJsonType((typeDef) => {
    const type = csharpTypeForJsonContext(typeDef);
    definitions.set(type, typeDef);
    if (
      typeDef.IsRequest() ||
      typeDef.ResponseEnvelope ||
      (typeDef.UsedInSecurity && typeDef.Type?.toString() !== "enum")
    ) {
      candidates.add(type);
    }
    if (typeDef.ResponseEnvelope) {
      for (const field of typeDef.Fields ?? []) {
        if (!isJsonMember(field) && field.Type.Type?.toString() === "class") {
          candidates.add(csharpTypeForJsonContext(field.Type));
        }
      }
    }
  });

  const reachable = new Set<string>();
  const visit = (t: TypeDef | undefined) => {
    while (t?.Type?.toString() === "array" || t?.Type?.toString() === "map") {
      t = t.ItemType;
    }
    if (!t || !SERIALIZABLE_TYPES.includes(t.Type?.toString() ?? "")) return;
    const type = csharpTypeForJsonContext(t);
    if (reachable.has(type)) return;
    reachable.add(type);
    const definition = definitions.get(type) ?? t;
    for (const field of definition.Fields ?? []) {
      if (isJsonMember(field)) visit(field.Type);
    }
    for (const assoc of definition.AssociatedTypes ?? []) visit(assoc);
    for (const m of definition.Discriminator?.Mapping ?? []) visit(m.Type);
  };
  for (const [type, typeDef] of definitions) {
    if (!candidates.has(type)) visit(typeDef);
  }
  const webhooks = { Operations: getWebhookOperations(), SubSDKs: [] };
  for (const typeDef of [
    ...collectOperationJsonTypeDefs(context.Global.AST.MainSDK),
    ...collectOperationJsonTypeDefs(webhooks as unknown as SDK),
  ]) {
    visit(typeDef);
  }

  return new Set([...candidates].filter((type) => !reachable.has(type)));
}

// ObjectJsonConverter writes these through their JsonTypeInfo when an `object`
// property holds one; no model field declares them. Uri and Version must keep
// their type names: the source generator derives a built-in converter from them.
const OBJECT_VALUE_LEAF_TYPES: {
  Type: string;
  Name: string;
  Net8Only?: true;
}[] = [
  { Type: "System.Uri", Name: "Uri" },
  { Type: "System.Version", Name: "Version" },
  { Type: "System.Net.HttpStatusCode", Name: "HttpStatusCode" },
  { Type: "System.Net.Http.HttpMethod", Name: "HttpMethod" },
  {
    Type: "System.Net.Http.HttpVersionPolicy",
    Name: "HttpVersionPolicy",
    Net8Only: true,
  },
  {
    Type: "System.Collections.Generic.KeyValuePair<string, System.Collections.Generic.IEnumerable<string>>",
    Name: "KeyValuePairStringIEnumerableString",
  },
];

function collectObjectValueLeafTypes(
  registrations: { Type: string; Name: string }[],
): { Type: string; Name: string; Condition: string }[] {
  const registered = new Set(
    registrations.map((r) => r.Type.replaceAll("global::", "")),
  );
  return OBJECT_VALUE_LEAF_TYPES.filter((l) => !registered.has(l.Type)).map(
    (l) => ({
      Type: l.Type,
      Name: l.Name,
      Condition: l.Net8Only && isNetstandard2() ? "NET8_0_OR_GREATER" : "",
    }),
  );
}

function collectJsonContextRegistrations(): { Type: string; Name: string }[] {
  const nonJsonTypes = collectNonJsonTypes();
  const typeRefs: { Type: string; Name: string }[] = [];
  const deps = new Map<string, { Type: string; Name: string }>();
  const formJsonDeps = new Map<string, { Type: string; Name: string }>();
  const visited = new Set<string>();
  const formVisited = new Set<string>();

  forEachBucketedJsonType((typeDef) => {
    // csharpTypeForJsonContext maps an error to its Payload DTO.
    const cs = csharpTypeForJsonContext(typeDef);
    if (nonJsonTypes.has(cs)) return;
    typeRefs.push({
      Type: cs.replaceAll("global::", ""),
      Name: jsonTypeInfoName(typeDef),
    });
    collectJsonContextDeps(typeDef, deps, visited);
    collectFormJsonContextTypes(typeDef, formJsonDeps, formVisited);
    collectUnionVariantTypes(typeDef, deps);
    collectAdditionalPropertiesValueTypes(typeDef, deps);
  });
  collectOperationJsonShapes(context.Global.AST.MainSDK, deps);

  return uniqueByType([
    ...typeRefs,
    ...deps.values(),
    ...formJsonDeps.values(),
  ]);
}

function jsonTypeInfoTypesByName(
  types: { Type: string; Name: string }[],
): Map<string, string> {
  const byName = new Map<string, string>();
  for (const ref of types) {
    const type = ref.Type.replaceAll("global::", "");
    const existing = byName.get(ref.Name);
    if (existing === undefined) {
      byName.set(ref.Name, type);
    } else if (existing !== type) {
      throw new Error(
        `JsonTypeInfo name ${ref.Name} maps to both ${existing} and ${type}`,
      );
    }
  }
  return byName;
}

let _jsonContextRegistrations: { Type: string; Name: string }[] | undefined;
let _jsonTypeInfoTypes: Map<string, string> | undefined;

// Computed once, outside the caller's import scope: sanitizeType records usings
// on the template currently being rendered.
function jsonContextRegistrations(): { Type: string; Name: string }[] {
  if (_jsonContextRegistrations) return _jsonContextRegistrations;
  const recursiveComputed = context.RecursiveComputed;
  context.RecursiveComputed = {};
  try {
    _jsonContextRegistrations = collectJsonContextRegistrations();
  } finally {
    context.RecursiveComputed = recursiveComputed;
  }
  _jsonTypeInfoTypes = jsonTypeInfoTypesByName(_jsonContextRegistrations);
  return _jsonContextRegistrations;
}

function registeredJsonTypeInfoType(name: string): string {
  if (!_jsonTypeInfoTypes) jsonContextRegistrations();
  const type = _jsonTypeInfoTypes!.get(name);
  if (type === undefined) {
    throw new Error(
      `JsonTypeInfo ${name} is not registered in the JSON context`,
    );
  }
  return type;
}

let _deprecatedJsonTypes: Set<string> | undefined;

function deprecatedJsonTypes(): Set<string> {
  if (_deprecatedJsonTypes) return _deprecatedJsonTypes;
  _deprecatedJsonTypes = new Set();
  forEachBucketedJsonType((typeDef) => {
    if (typeDef.Comments?.Deprecated && typeDef.Type.toString() !== "error") {
      _deprecatedJsonTypes!.add(
        csharpTypeForJsonContext(typeDef).replaceAll("global::", ""),
      );
    }
  });
  return _deprecatedJsonTypes;
}

function jsonTypeReferencesDeprecated(type: string): boolean {
  const deprecated = deprecatedJsonTypes();
  if (deprecated.size === 0) return false;
  return (
    type.replaceAll("global::", "").match(/[A-Za-z_][A-Za-z0-9_.]*/g) ?? []
  ).some((name) => deprecated.has(name));
}
registerTemplateFunc(
  "jsonTypeReferencesDeprecated",
  jsonTypeReferencesDeprecated,
);

const CSHARP_TYPE_KEYWORDS = new Set([
  "bool",
  "byte",
  "sbyte",
  "char",
  "short",
  "ushort",
  "int",
  "uint",
  "long",
  "ulong",
  "float",
  "double",
  "decimal",
  "string",
  "object",
]);

function globalJsonContextType(type: string): string {
  return type
    .replaceAll("global::", "")
    .replace(/[A-Za-z_][A-Za-z0-9_.]*/g, (name) => {
      if (name.includes(".")) return `global::${name}`;
      if (CSHARP_TYPE_KEYWORDS.has(name)) return name;
      throw new Error(`cannot qualify ${name} in JSON context type ${type}`);
    });
}

registerTemplateFunc("globalJsonContextType", globalJsonContextType);

interface NullCheckedType {
  Type: string;
  Fields: { JsonName: string; Required: boolean }[];
}

function forEachJsonObjectType(
  visitObject: (t: TypeDef, type: string) => void,
): void {
  const visited = new Set<string>();
  const nonJsonTypes = collectNonJsonTypes();

  forEachBucketedJsonType((t) => {
    const kind = t.Type?.toString() ?? "";
    if (t.Truncated || (kind !== "class" && kind !== "error")) return;
    const type = csharpTypeForJsonContext(t);
    if (visited.has(type)) return;
    visited.add(type);
    if (!nonJsonTypes.has(type)) visitObject(t, type);
  });
}

function collectNullCheckedTypes(): NullCheckedType[] {
  const result: NullCheckedType[] = [];
  forEachJsonObjectType((t, type) => {
    const fields = (t.Fields ?? [])
      .filter((f) => {
        const state = requiredState(f);
        return (
          (state === "DisallowNull" ||
            (state === "Always" && !isValueType(f.Type))) &&
          v2RequiredEligible(f)
        );
      })
      .map((f) => ({
        JsonName: jsonFieldNameLiteral(getJsonAnnotation(f)!),
        Required: requiredState(f) === "Always",
      }));
    if (fields.length > 0) result.push({ Type: type, Fields: fields });
  });
  return result;
}

interface ConstFieldsType {
  Type: string;
  Deprecated: boolean;
  Fields: {
    JsonName: string;
    Member: string;
    Value: string;
    IntegralToken: string;
    Required: boolean;
    Nullable: boolean;
    WriteLiteral: boolean;
  }[];
}

const LITERAL_WRITE_CONST_TYPES = [
  "date",
  "date-time",
  "decimal",
  "float32",
  "bigint",
];

const STRING_WIRE_CONST_TYPES = ["string", "date", "date-time"];
const NUMBER_WIRE_CONST_TYPES = [
  "integer",
  "int32",
  "bigint",
  "number",
  "float32",
  "decimal",
];
const INTEGRAL_CONST_TYPES = ["integer", "int32", "bigint"];
const JSON_NUMBER = /^-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?$/;

function csharpStringLiteralContent(value: string): string {
  return value.replace(/[\\"\u0000-\u001f\u0085\u2028\u2029]/g, (c) =>
    c === "\\" || c === '"'
      ? `\\${c}`
      : `\\u${c.charCodeAt(0).toString(16).padStart(4, "0")}`,
  );
}

function constWireKind(field: FieldDef): string {
  const kind = field.Type.Type?.toString() ?? "";
  return kind === "enum" ? field.Type.Enum?.Type?.Type?.toString() ?? "" : kind;
}

function constWireToken(field: FieldDef): { json: string; integral: string } {
  const value = field.Const!.Value;
  if (value === null || value === undefined)
    return { json: "null", integral: "" };

  let kind = constWireKind(field);
  if (kind === "any") {
    kind =
      typeof value === "boolean"
        ? "boolean"
        : typeof value === "number"
        ? "number"
        : "string";
  }
  const stringWire =
    STRING_WIRE_CONST_TYPES.includes(kind) ||
    ((kind === "bigint" || kind === "decimal") &&
      field.Type.Format === "string");

  if (stringWire && typeof value !== "object") {
    return { json: JSON.stringify(`${value}`), integral: "" };
  }
  if (kind === "boolean" && typeof value === "boolean") {
    return { json: `${value}`, integral: "" };
  }
  if (NUMBER_WIRE_CONST_TYPES.includes(kind) && typeof value !== "object") {
    const json = `${value}`;
    if (JSON_NUMBER.test(json)) {
      const integral =
        INTEGRAL_CONST_TYPES.includes(kind) && /^-?\d+$/.test(json)
          ? json.replace(/^-0$/, "0")
          : "";
      return { json, integral };
    }
  }
  throw new Error(
    `unsupported const value '${JSON.stringify(
      value,
    )}' of type '${kind}' for field '${field.OriginalName}'`,
  );
}

function collectConstFieldsTypes(): ConstFieldsType[] {
  const result: ConstFieldsType[] = [];
  forEachJsonObjectType((t, type) => {
    const className = sanitizeClassName(t.Name, false);
    const constFields = (t.Fields ?? []).filter((f) => {
      const annotation = getJsonAnnotation(f);
      return (
        f.Const !== undefined &&
        f.Const !== null &&
        annotation !== undefined &&
        !annotation.Ignore &&
        !f.IsAdditionalProperties
      );
    });
    const fields = constFields.map((f) => {
      const token = constWireToken(f);
      return {
        JsonName: jsonFieldNameLiteral(getJsonAnnotation(f)!),
        Member: sanitizeFieldName(f.Name, className),
        Value: csharpStringLiteralContent(token.json),
        IntegralToken: token.integral ? `"${token.integral}"` : "null",
        Required: !f.Optional,
        Nullable: f.Nullable,
        WriteLiteral: LITERAL_WRITE_CONST_TYPES.includes(constWireKind(f)),
      };
    });
    if (fields.length > 0)
      result.push({
        Type: type,
        Deprecated:
          jsonTypeReferencesDeprecated(type) ||
          constFields.some(
            (f) => f.Comments?.Deprecated || typeReferencesDeprecated(f.Type),
          ),
        Fields: fields,
      });
  });
  return result;
}

function getJsonContextJobs(types: { Type: string; Name: string }[]): Job[] {
  const className = getJsonContextClassName();
  return [
    createTemplateFileJob(
      "json-context.cs.stmpl",
      `${getSDKTopLevelFolder()}/${getJsonContextLocation("")}/${className}.cs`,
      {
        Types: types,
        ObjectValueTypes: collectObjectValueLeafTypes(types),
        Namespace: getJsonContextNamespace(),
        ClassName: className,
        Converters: getJsonContextConverters(),
        NumberHandling: JSON_NUMBER_HANDLING,
      },
    ),
  ];
}

function getJsonOptionsJobs(): Job[] {
  const rootLocation = getJsonContextLocation("");
  const rootNamespace = getJsonContextNamespace();

  return [
    createTemplateFileJob(
      "json-options.cs.stmpl",
      `${getSDKTopLevelFolder()}/${rootLocation}/JsonOptions.cs`,
      {
        Resolvers: `${rootNamespace}.${getJsonContextClassName()}.Default`,
        Namespace: rootNamespace,
        Converters: getJsonContextConverters().map((c) =>
          c === getObjectJsonConverterType()
            ? "_objectConverter"
            : `new ${c}()`,
        ),
        NumberHandling: JSON_NUMBER_HANDLING,
        NullCheckedTypes: collectNullCheckedTypes(),
        ConstFieldsTypes: collectConstFieldsTypes(),
        AdditionalPropertiesTypes: collectAdditionalPropertiesTypes(),
        HasOpenUnion: hasAnyOpenUnion(),
      },
    ),
    createTemplateFileJob(
      "object-json-converter.cs.stmpl",
      `${getSDKTopLevelFolder()}/${rootLocation}/ObjectJsonConverter.cs`,
      {
        Namespace: rootNamespace,
      },
    ),
    createTemplateFileJob(
      "json-serialization.cs.stmpl",
      `${getSDKTopLevelFolder()}/${rootLocation}/JsonSerialization.cs`,
      {
        Namespace: rootNamespace,
      },
    ),
  ];
}

interface UnionVariant {
  FieldName: string; // PascalCase property name (+ "Payload" for errors)
  FieldType: string; // C# type expression for property declaration
  CsType: string; // FQN for JsonTypeInfo<T> generic arg
  TypeInfo: string; // JsonTypeInfo<CsType> expression over the factory's `options`
  DiscriminatorValues: string[]; // disc-mapping names that resolve to this variant; empty for undiscriminated
}

// A union variant has no property to carry a converter attribute, so variants
// the SDK formats with its own converters (bigint/decimal in both wires,
// date-time, free-form, NodaTime dates) get a JsonTypeInfo built over that
// converter: application options combined with the public resolver lack them.
// The format converters cover a scalar or one list/map level
// (FormatJsonConverters.CanConvert); deeper variants keep the options' lookup.
function unionVariantTypeInfo(variantType: TypeDef, csType: string): string {
  const valueInfo = (converter: string) =>
    `global::System.Text.Json.Serialization.Metadata.JsonMetadataServices.CreateValueInfo<${csType}>(options, ${converter})`;
  const isContainer = (t: TypeDef | undefined) =>
    t?.Type?.toString() === "array" || t?.Type?.toString() === "map";
  const leaf = isContainer(variantType) ? variantType.ItemType : variantType;
  if (!leaf || isContainer(leaf)) {
    return `(global::System.Text.Json.Serialization.Metadata.JsonTypeInfo<${csType}>)options.GetTypeInfo(typeof(${csType}))!`;
  }
  const factory = getStjConverterFactory(leaf);
  if (factory) {
    return valueInfo(
      `new ${factory}().CreateConverter(typeof(${csType}), options)!`,
    );
  }
  const kind = leaf.Type?.toString();
  if (kind === "any" && leaf === variantType) {
    return valueInfo(`new ${getObjectJsonConverterType()}()`);
  }
  if (kind === "date" && requiresNodatime()) {
    const utilsNs = getScopeNamespace("utils", true);
    return valueInfo(
      `global::${utilsNs}.FormatJsonConverters.Create(typeof(${csType}), new global::${utilsNs}.LocalDateJsonConverter())`,
    );
  }
  return `(global::System.Text.Json.Serialization.Metadata.JsonTypeInfo<${csType}>)options.GetTypeInfo(typeof(${csType}))!`;
}

// Single source of truth for union-variant derivation. Consumed by
// union-discr.cs.stmpl / union-undiscr.cs.stmpl for property + factory-param
// emission.
//
// csharpTypeForJsonContext returns class/union/error names qualified with
// their model namespace (no `global::`) but emits non-aliased primitives
// bare (e.g. `BigInteger`, `DateTime`). The JsonOptions template adds
// matching `using` directives so bare names resolve. Variant types keep
// nullable reference items (`List<Pet?>`) to match the model property type.
function getUnionVariants(typeDef: TypeDef): UnionVariant[] {
  const isErr = isUnionOfErrors(typeDef);
  const result: UnionVariant[] = [];
  const byField = new Map<string, UnionVariant>();

  const addOrMerge = (variantType: TypeDef, discName: string | null) => {
    const fieldName = sanitizeUnionVariantFieldName(variantType, typeDef);
    let fieldType = sanitizeType(
      variantType,
      false,
      variantType.OutputLocation,
    );
    if (isErr) {
      fieldType += "Payload";
    }
    let entry = byField.get(fieldName);
    if (!entry) {
      const csType = globalJsonContextType(
        csharpTypeForJsonContext(variantType, true),
      );
      entry = {
        FieldName: fieldName,
        FieldType: fieldType,
        CsType: csType,
        TypeInfo: unionVariantTypeInfo(variantType, csType),
        DiscriminatorValues: [],
      };
      byField.set(fieldName, entry);
      result.push(entry);
    }
    if (discName !== null) entry.DiscriminatorValues.push(discName);
  };

  if (typeDef.Discriminator?.Mapping) {
    for (const m of typeDef.Discriminator.Mapping) addOrMerge(m.Type, m.Name);
  } else {
    for (const at of typeDef.AssociatedTypes ?? []) addOrMerge(at, null);
  }
  return result;
}
registerTemplateFunc("getUnionVariants", getUnionVariants);
