const cSharpReservedClasses = [
  "Console",
  "Enum",
  "Environment",
  "Exception",
  "Object",
  "Type",
  "Uri",
  "Version",
  "NotImplementedException",
  "SystemException",
  "AccessViolationException",
  "AggregateException",
  "AppDomainUnloadedException",
  "ApplicationException",
  "ArgumentException",
  "ArgumentNullException",
  "ArgumentOutOfRangeException",
  "ArithmeticException",
  "ArrayTypeMismatchException",
  "BadImageFormatException",
  "CannotUnloadAppDomainException",
  "ContextMarshalException",
  "DataMisalignedException",
  "DivideByZeroException",
  "DllNotFoundException",
  "DuplicateWaitObjectException",
  "EntryPointNotFoundException",
  "ExecutionEngineException",
  "FieldAccessException",
  "FormatException",
  "IndexOutOfRangeException",
  "InsufficientMemoryException",
  "InvalidCastException",
  "InvalidOperationException",
  "InvalidProgramException",
  "InvalidTimeZoneException",
  "MemberAccessException",
  "MethodAccessException",
  "MissingFieldException",
  "MissingMemberException",
  "MissingMethodException",
  "MulticastNotSupportedException",
  "NotCancelableException",
  "NotFiniteNumberException",
  "NotImplementedException",
  "NotSupportedException",
  "NullReferenceException",
  "ObjectDisposedException",
  "OperationCanceledException",
  "OutOfMemoryException",
  "OverflowException",
  "PlatformNotSupportedException",
  "RankException",
  "StackOverflowException",
  "SystemException",
  "TimeoutException",
  "TimeZoneNotFoundException",
  "TypeAccessException",
  "TypeInitializationException",
  "TypeLoadException",
  "TypeUnloadedException",
  "UnauthorizedAccessException",
  "UriFormatException",
  "Exception",
  "ConstraintException",
  "DataException",
  "DBConcurrencyException",
  "DeleteRowInaccessibleException",
  "DuplicateNameException",
  "EvaluateException",
  "InRowChangingEventException",
  "InvalidConstraintException",
  "InvalidExpressionException",
  "MissingPrimaryKeyException",
  "NoNullAllowedException",
  "OperationAbortedException",
  "ReadOnlyException",
  "RowNotInTableException",
  "StrongTypingException",
  "SyntaxErrorException",
  "TypedDataSetGeneratorException",
  "VersionNotFoundException",
  "Exception",
  "DirectoryNotFoundException",
  "DriveNotFoundException",
  "EndOfStreamException",
  "File",
  "FileFormatException",
  "FileLoadException",
  "FileNotFoundException",
  "InternalBufferOverflowException",
  "InvalidDataException",
  "IOException",
  "PathTooLongException",
  "PipeException",
  "SseEvent",
  "OptionalNullable",
];

const cachedTypeConflicts = new Map<string, boolean>();

// csharpv2 generated source references models by their global:: names, except names a model file declares itself;
// usage snippets and docs use short names.
let csharpV2ShortModelReferences = false;

function withShortModelReferences<T>(render: () => T): T {
  const previous = csharpV2ShortModelReferences;
  csharpV2ShortModelReferences = true;
  try {
    return render();
  } finally {
    csharpV2ShortModelReferences = previous;
  }
}

function setShortModelReferences(enabled: boolean): string {
  csharpV2ShortModelReferences = enabled;
  return "";
}

registerTemplateFunc("setShortModelReferences", setShortModelReferences);

function modelTypeReference(className: string, outputLocation: string): string {
  if (!isCsharpV2() || csharpV2ShortModelReferences) {
    return className;
  }
  return `global::${getModelNamespace(outputLocation, true)}.${className}`;
}

registerTemplateFunc("modelTypeReference", modelTypeReference);

// @ts-ignore
function csharpV2ModelNamespace(typeDef: TypeDef): string {
  return getModelNamespace(typeDef.OutputLocation, true);
}

// Types that csharpv2 SDK classes name without qualification, from their own namespace or the Utils import.
const csharpV2SDKScopeTypeNames = [
  "SDKBuilder",
  "SDKConfig",
  "SDKConfiguration",
  "AdditionalProperties",
  "BigIntegerConverterHelpers",
  "BigIntegerJsonConverter",
  "BigIntegerJsonConverterFactory",
  "BigIntegerStringJsonConverter",
  "BigIntegerStringJsonConverterFactory",
  "Constants",
  "DateTimeJsonConverter",
  "DateTimeJsonConverterFactory",
  "DecimalConverterHelpers",
  "DecimalJsonConverter",
  "DecimalJsonConverterFactory",
  "DecimalStringJsonConverter",
  "DecimalStringJsonConverterFactory",
  "DefaultHttpClient",
  "FormatJsonConverters",
  "FormSerializer",
  "IDefaultHttpClient",
  "IOpenEnum",
  "ISDKHttpClient",
  "JsonPath",
  "ListJsonConverter",
  "MultipartSerializer",
  "NullableValueJsonConverter",
  "RequestBodySerializer",
  "RequestTimeout",
  "SDKHttpClient",
  "StringKeyDictionaryJsonConverter",
  "UnsupportedFormatJsonConverter",
  "UnsupportedFormatJsonConverterFactory",
  "URLBuilder",
  "Utilities",
];

// Types in the namespaces that ImplicitUsings imports, likely to be used as model names. Usage snippets and docs
// show these models namespace-qualified.
const csharpV2UsageSystemTypeNames = [
  "Action",
  "Array",
  "Attribute",
  "Buffer",
  "Comparer",
  "Convert",
  "DateOnly",
  "DateTime",
  "Delegate",
  "Dictionary",
  "Directory",
  "Enumerable",
  "File",
  "FileInfo",
  "Guid",
  "HttpClient",
  "HttpContent",
  "HttpMethod",
  "HttpRequestMessage",
  "HttpResponseMessage",
  "Index",
  "KeyValuePair",
  "Lazy",
  "List",
  "Lock",
  "Math",
  "Memory",
  "Monitor",
  "Mutex",
  "Nullable",
  "Parallel",
  "Path",
  "Queue",
  "Random",
  "Range",
  "Semaphore",
  "Stack",
  "Stream",
  "String",
  "Task",
  "Thread",
  "TimeOnly",
  "TimeSpan",
  "Timeout",
  "Timer",
  "Tuple",
];

// @ts-ignore
function doesTypeConflict(className: string, outputLocation: string): boolean {
  let cacheKey = className;

  function cache(conflicts: boolean): boolean {
    cachedTypeConflicts.set(cacheKey, conflicts);
    return conflicts;
  }

  if (cachedTypeConflicts.has(cacheKey)) {
    return cachedTypeConflicts.get(cacheKey)!;
  }

  if (cSharpReservedClasses.includes(className)) {
    return cache(true);
  }

  if (
    isCsharpV2() &&
    (csharpV2SDKScopeTypeNames.includes(className) ||
      csharpV2UsageSystemTypeNames.includes(className))
  ) {
    return cache(true);
  }

  if (doesTypeConflictWithSDK(className, context.Global.AST.MainSDK)) {
    return cache(true);
  }

  if (outputLocation != "") {
    cacheKey = `${outputLocation}/${className}`;
    if (cachedTypeConflicts.has(cacheKey)) {
      return cachedTypeConflicts.get(cacheKey)!;
    }
  }

  const typeBuckets: Record<string, TypeDef[]> = {};

  for (const [outputLocation, models] of sequencedMapEntries(
    context.Global.AST.BucketedTypes,
  )) {
    for (const [, types] of sequencedMapEntries(models)) {
      for (const t of types) {
        if (!typeBuckets[outputLocation]) {
          typeBuckets[outputLocation] = [];
        }

        typeBuckets[outputLocation].push(t);
      }
    }
  }
  for (const t of methodOptionsTypes()) {
    (typeBuckets[t.OutputLocation] ??= []).push(t);
  }

  for (const bucketName in typeBuckets) {
    if (bucketName == outputLocation) {
      continue;
    }

    const bucket = typeBuckets[bucketName];

    for (const i in bucket) {
      const t = bucket[i];
      if (sanitizeClassName(t.Name, false) == className) {
        return cache(true);
      }
    }
  }

  return cache(false);
}

function doesTypeConflictWithSDK(className: string, sdk: SDK): boolean {
  if (className == sanitizeSDKName(sdk.Type.Name)) {
    return true;
  }

  for (const subSDK of sdk.SubSDKs) {
    if (doesTypeConflictWithSDK(className, subSDK)) {
      return true;
    }
  }

  return false;
}

// Detects two namespace collision scenarios that require fully-qualified
// references in C#:
//
// 1. Segment conflict: a type name matches the first segment of a namespace
//    path (e.g. a class "Models" shadows "Models.Shared.SomeType"), making
//    qualified references ambiguous.
//
// 2. Parent duplication: a model output location produces a namespace path
//    where a child segment duplicates its parent (e.g. Models/Models from
//    x-speakeasy-model-namespace: models), creating ambiguous `using`
//    directives.
let _hasNamespaceConflict: boolean | undefined;
function hasNamespaceConflict(): boolean {
  if (_hasNamespaceConflict !== undefined) return _hasNamespaceConflict;

  const rootSegments = new Set<string>();

  for (const [outputLocation] of sequencedMapEntries(
    context.Global.AST.BucketedTypes,
  )) {
    const modelLocation = getModelsLocation(outputLocation);
    const segments = modelLocation.split("/");

    if (segments[0]) {
      rootSegments.add(segments[0]);
    }

    // Check for parent duplication (e.g. Models/Models)
    const seen = new Set<string>();
    seen.add(segments[0] ?? "");
    for (let i = 1; i < segments.length; i++) {
      if (seen.has(segments[i])) {
        _hasNamespaceConflict = true;
        return true;
      }
      seen.add(segments[i]);
    }
  }

  // Check for type names that shadow a root namespace segment
  for (const [, models] of sequencedMapEntries(
    context.Global.AST.BucketedTypes,
  )) {
    for (const [, types] of sequencedMapEntries(models)) {
      for (const t of types) {
        if (rootSegments.has(sanitizeClassName(t.Name, false))) {
          _hasNamespaceConflict = true;
          return true;
        }
      }
    }
  }
  for (const t of methodOptionsTypes()) {
    if (rootSegments.has(sanitizeClassName(t.Name, false))) {
      _hasNamespaceConflict = true;
      return true;
    }
  }

  _hasNamespaceConflict = false;
  return false;
}
