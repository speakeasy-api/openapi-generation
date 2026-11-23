function getJsonContextBucketPrefix(
  outputLocation: string,
  modelNamespace: string = "",
): string {
  if (outputLocation) {
    const lastSegment = outputLocation.split("/").pop();
    if (lastSegment) {
      return sanitizeClassName(lastSegment);
    }
  }

  return modelNamespace.split(".").pop() || getScopePath("models");
}

function getJsonContextClassName(outputLocation: string): string {
  return `${getJsonContextBucketPrefix(outputLocation)}JsonContext`;
}

// Types discovered transitively whose short names collide across namespaces (Foo.Pet,
// Bar.Pet) raise SYSLIB1031. Collects them, and wrappers whose default names collide
// (List<Foo.Pet>, List<Bar.Pet>), as explicit entries with a TypeInfoPropertyName.
function collectJsonContextCrossNsDeps(
  typeDef: TypeDef,
  outputLocation: string,
  deps: Map<string, { Type: string; Name: string }>,
  visited: Set<string>,
): void {
  const id = `${typeDef.OutputLocation ?? ""}::${typeDef.Name}`;
  if (visited.has(id) || typeDef.Truncated) return;
  visited.add(id);

  const visit = (typeRef: TypeDef) => {
    const t = recordCollectionWrappers(typeRef, deps);
    if (!t) return;

    if (t.OutputLocation && t.OutputLocation !== outputLocation) {
      const className = sanitizeClassName(t.Name);
      const fqn = `${getModelNamespace(t.OutputLocation)}.${className}`;
      if (!deps.has(fqn)) {
        deps.set(fqn, {
          Type: fqn,
          Name: `${getJsonContextBucketPrefix(t.OutputLocation)}${className}`,
        });
      }
    }

    collectJsonContextCrossNsDeps(t, outputLocation, deps, visited);
  };

  for (const field of typeDef.Fields ?? []) {
    visit(field.Type);
    recordFieldWrapperTypes(field, deps);
  }
  for (const assoc of typeDef.AssociatedTypes ?? []) visit(assoc);

  // Each context resolves union converters in isolation: a cross-namespace union
  // needs its variant types registered here too.
  collectUnionVariantTypes(typeDef, deps);
}

// Operation shapes get no cross-namespace pass (the root context is built from
// them alone): declare only the reachable types whose default names collide.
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
  outputLocation: string,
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
      collectFormJsonContextTypes(field.Type, outputLocation, deps, visited);
    }
  }
}

// Walks operation request-body and response-variant TypeDefs that are
// serialized as JSON, collecting primitive / array / map / empty-location
// shapes that don't otherwise live in BucketedTypes. Result is keyed by
// target output-location (the bucket whose JsonContext should register the
// shape), so the registration ends up where `jsonTypeInfoRef` will look for
// it at the call site.
function collectOperationJsonShapes(
  sdk: SDK,
  perBucket: Map<string, Map<string, { Type: string; Name: string }>>,
  visited: Set<string>,
): void {
  for (const op of sdk.Operations ?? []) {
    if (
      `${op.SerializationMethod ?? ""}` === "json" &&
      op.Request?.RequestBody?.Type
    ) {
      recordOperationShape(op.Request.RequestBody.Type, perBucket, visited);
    }
    for (const response of op.Response?.Responses ?? []) {
      for (const content of response.Content ?? []) {
        const method = `${content.SerializationMethod ?? ""}`;
        if (method === "json" && content.Content?.Type) {
          recordOperationShape(content.Content.Type, perBucket, visited);
        } else if (
          method === "eventstream" &&
          content.Content?.Type?.ItemType
        ) {
          recordOperationShape(
            content.Content.Type.ItemType,
            perBucket,
            visited,
          );
        }
      }
    }
  }
  for (const subSDK of sdk.SubSDKs ?? []) {
    collectOperationJsonShapes(subSDK, perBucket, visited);
  }
}

function bucketKeyForShape(typeDef: TypeDef): string {
  const kind = typeDef.Type?.toString() ?? "";
  if (kind === "array" || kind === "map") {
    return typeDef.ItemType?.OutputLocation || "";
  }
  return typeDef.OutputLocation || "";
}

function recordOperationShape(
  typeDef: TypeDef,
  perBucket: Map<string, Map<string, { Type: string; Name: string }>>,
  visited: Set<string>,
): void {
  if (!typeDef) return;
  // Keyed by C# type: TypeDef.Name is empty for collection wrappers.
  const id = csharpTypeForJsonContext(typeDef);
  if (visited.has(id)) return;
  visited.add(id);

  const kind = typeDef.Type?.toString() ?? "";

  const record = (bucket: string) => {
    const csharpType = csharpTypeForJsonContext(typeDef);
    const name = jsonTypeInfoName(typeDef);
    let m = perBucket.get(bucket);
    if (!m) {
      m = new Map();
      perBucket.set(bucket, m);
    }
    m.set(csharpType, { Type: csharpType, Name: name });
    collectJsonContextShapeCollisions(typeDef, m);
  };

  // The main loop registers named types; walk their fields for nested shapes.
  if (
    kind === "class" ||
    kind === "enum" ||
    kind === "union" ||
    kind === "error"
  ) {
    if (!typeDef.OutputLocation) {
      record("");
    }
    for (const field of typeDef.Fields ?? []) {
      recordOperationShape(field.Type, perBucket, visited);
    }
    return;
  }

  if (kind === "array" || kind === "map") {
    record(bucketKeyForShape(typeDef));
    if (typeDef.ItemType) {
      recordOperationShape(typeDef.ItemType, perBucket, visited);
    }
    return;
  }

  // Primitive scalar (string, long, decimal, bool, BigInteger, DateTime, …).
  // Bucket = "" so it lands on the top-level ModelsJsonContext.
  record("");
}

// Source-gen contexts need our runtime converters baked into their `.Default`
// options so each generated JsonTypeInfo<T> resolves property-level converters
// against them. In particular, `object`-typed properties pick up
// ObjectJsonConverter and round-trip to native CLR types instead of
// JsonElement. The same list is mirrored at runtime in JsonOptions.SerializerOptions
// so direct callsites and the resolver chain agree on conversion behavior.
function getJsonContextConverters(): string[] {
  const rootNs = getJsonContextNamespace();
  const utilsNs = getScopeNamespace("utils", true);
  return [
    `global::${rootNs}.ObjectJsonConverter`,
    `global::${utilsNs}.BigIntegerJsonConverterFactory`,
    `global::${utilsNs}.DecimalJsonConverterFactory`,
    `global::${utilsNs}.DateTimeJsonConverterFactory`,
  ];
}

function collectOpShapesForMainSDK(): Map<
  string,
  Map<string, { Type: string; Name: string }>
> {
  const opShapesPerBucket = new Map<
    string,
    Map<string, { Type: string; Name: string }>
  >();
  collectOperationJsonShapes(
    context.Global.AST.MainSDK,
    opShapesPerBucket,
    new Set<string>(),
  );
  return opShapesPerBucket;
}

// @ts-ignore
function getJsonContextJobs(): Job[] {
  const jobs: Job[] = [];

  const pushContextJob = (
    outputLocation: string,
    types: { Type: string; Name: string }[],
  ) => {
    const className = getJsonContextClassName(outputLocation);
    jobs.push(
      createTemplateFileJob(
        "json-context.cs.stmpl",
        `${getSDKTopLevelFolder()}/${getJsonContextLocation(
          outputLocation,
        )}/${className}.cs`,
        {
          Types: types,
          Namespace: getJsonContextNamespace(outputLocation),
          ClassName: className,
          Converters: getJsonContextConverters(),
        },
      ),
    );
  };

  const opShapesPerBucket = collectOpShapesForMainSDK();

  const bucketedTypes = sequencedMapEntries(context.Global.AST.BucketedTypes);
  const bucketsWithRefs = new Set<string>();

  for (const [outputLocation, buckets] of bucketedTypes) {
    const typeRefs: { Type: string; Name: string }[] = [];
    const crossNsDeps = new Map<string, { Type: string; Name: string }>();
    const formJsonDeps = new Map<string, { Type: string; Name: string }>();
    const visited = new Set<string>();
    const formVisited = new Set<string>();

    for (const [, typeDefs] of sequencedMapEntries(buckets)) {
      for (const typeDef of typeDefs) {
        if (!SERIALIZABLE_TYPES.includes(typeDef.Type?.toString() ?? ""))
          continue;
        // csharpTypeForJsonContext maps an error to its Payload DTO.
        const cs = csharpTypeForJsonContext(typeDef).replaceAll("global::", "");
        const name = jsonTypeInfoName(typeDef);
        typeRefs.push({ Type: cs, Name: name });
        collectJsonContextCrossNsDeps(
          typeDef,
          outputLocation,
          crossNsDeps,
          visited,
        );
        collectFormJsonContextTypes(
          typeDef,
          outputLocation,
          formJsonDeps,
          formVisited,
        );
        collectUnionVariantTypes(typeDef, crossNsDeps);
      }
    }

    for (const dep of crossNsDeps.values()) {
      typeRefs.push(dep);
    }
    for (const dep of formJsonDeps.values()) {
      typeRefs.push(dep);
    }

    // Pull operation-driven primitive / array / map shapes that should live
    // on this scope's context. Dedupe against existing typeRefs by Type.
    const existingTypes = new Set(typeRefs.map((r) => r.Type));
    for (const dep of opShapesPerBucket.get(outputLocation)?.values() ?? []) {
      if (!existingTypes.has(dep.Type)) typeRefs.push(dep);
    }

    pushContextJob(outputLocation, typeRefs);

    bucketsWithRefs.add(outputLocation);
  }

  // Buckets holding only operation shapes, typically the root "", get their own context.
  for (const [outputLocation, deps] of opShapesPerBucket) {
    if (bucketsWithRefs.has(outputLocation)) continue;
    if (deps.size === 0) continue;
    pushContextJob(outputLocation, [...deps.values()]);
  }

  return jobs;
}

// @ts-ignore
function getJsonOptionsJobs(): Job[] {
  const contexts: { Namespace: string; ClassName: string }[] = [];
  const bucketedTypes = sequencedMapEntries(context.Global.AST.BucketedTypes);

  const seenLocations = new Set<string>();
  for (const [outputLocation] of bucketedTypes) {
    contexts.push({
      Namespace: getJsonContextNamespace(outputLocation),
      ClassName: getJsonContextClassName(outputLocation),
    });
    seenLocations.add(outputLocation);
  }

  // Operation-driven primitives / array / map shapes may produce additional
  // contexts (most notably the top-level ModelsJsonContext for empty bucket).
  // Register them as resolvers too so JsonOptions.SerializerOptions can find
  // their JsonTypeInfo<T> entries at runtime.
  const opShapesPerBucket = collectOpShapesForMainSDK();
  for (const [outputLocation, deps] of opShapesPerBucket) {
    if (deps.size === 0 || seenLocations.has(outputLocation)) continue;
    contexts.push({
      Namespace: getJsonContextNamespace(outputLocation),
      ClassName: getJsonContextClassName(outputLocation),
    });
    seenLocations.add(outputLocation);
  }

  const rootLocation = getJsonContextLocation("");
  const rootNamespace = getJsonContextNamespace();

  return [
    createTemplateFileJob(
      "json-options.cs.stmpl",
      `${getSDKTopLevelFolder()}/${rootLocation}/JsonOptions.cs`,
      {
        Contexts: contexts,
        Resolvers: contexts
          .map((ctx) => `${ctx.Namespace}.${ctx.ClassName}.Default`)
          .join(",\n            "),
        Namespace: rootNamespace,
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
  DiscriminatorValues: string[]; // disc-mapping names that resolve to this variant; empty for undiscriminated
}

// Single source of truth for union-variant derivation. Consumed by
// union-discr.cs.stmpl / union-undiscr.cs.stmpl for property + factory-param
// emission.
//
// csharpTypeForJsonContext returns class/union/error FQNs already
// qualified with `global::` but emits non-aliased primitives bare
// (e.g. `BigInteger`, `DateTime`). The JsonOptions template adds
// matching `using` directives so bare names resolve.
// @ts-ignore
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
      entry = {
        FieldName: fieldName,
        FieldType: fieldType,
        CsType: csharpTypeForJsonContext(variantType),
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
