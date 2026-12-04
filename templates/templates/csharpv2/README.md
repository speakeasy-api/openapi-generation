# csharpv2 template

`csharpv2` is template version `v2` of the `csharp` target. It generates C# SDKs that serialize JSON with
System.Text.Json source generation and are trimming- and NativeAOT-safe on net8.0 and later. It is an overlay
template on the `csharp` (v1) base template and only contains the files that differ.

This README is for contributors to the templates. The general inheritance rules (lookup order, `require`
resolution, shared script scope) are in [`internal/templatedir/README.md`](../../../internal/templatedir/README.md).

## How csharpv2 builds on csharp

Selection. The target is still `csharp` and its `gen.yaml` key is still `csharp`. `templateVersion: v2` in that
block selects the `csharpv2` template; `-l csharpv2` on `cmd/generate` selects it directly. Templates test the
version with `isCsharpV2()` (JavaScript) or `isCsharpV2` (Go templates), registered in
[`../csharp/includes/templateVersion.ts`](../csharp/includes/templateVersion.ts). It reads `templateVersion` from
`gen.yaml`: set `templateVersion: v2` in `gen.yaml` also when generating with `-l csharpv2` (the generator only
rewrites the key when it is present), otherwise shared templates render their v1 branches. Every csharpv2 test config
sets it.

[`template.yaml`](template.yaml) contains `baseTemplate: csharp`.

Entry point and include chain. `csharpv2` has no `main.ts`: `csharp/main.ts` runs, and its
`require("includes/includes.ts")` resolves to [`includes/includes.ts`](includes/includes.ts) here. That file first
requires the whole base chain (`../csharp/includes/includes.ts`), then `includes/auxiliary.ts` and the
`includes/v2/*.ts` files. `csharp/main.ts` adds the v2-only jobs (`getCsharpV2Jobs`, `includes/v2/main.ts`) when
`isCsharpV2()` is true.

Overrides live in `includes/v2/`, one file per concern, and replace only what differs:

- a JavaScript function is redefined under the same name, for example `getSDKDependencies` in
  `includes/v2/dependencies.ts` and `templateAuxiliaryFiles` in `includes/auxiliary.ts`;
- a Go template function is re-registered with `unregisterTemplateFunc` + `registerTemplateFunc`, for example
  `getModelsLocation` in `includes/v2/namespaces.ts`.

A new file needs a `require("./v2/<file>.ts")` line in `includes/includes.ts`. `tsc` does not see the base scripts:
declare each base helper you call in `includes/v2/globals.d.ts` and mark a redefined function `// @ts-ignore`. A
function that scripts call and templates use needs both the redefinition and the re-registration.

A file in `includes/` named like a base include does not replace it (the base chain resolves its relative `require`s
in `csharp/includes/`); it runs only if `includes/includes.ts` requires it, after the base file. `includes/auxiliary.ts`
is the one such file.

Top-level `.stmpl` templates that also exist in `csharp` replace the base files; the rest exist only here.

`config.ts` replaces `csharp/config.ts` as a whole, because the executor loads one entry script. It requires the base
file as a module (`require("../csharp/config.ts")`) and declares every entry function again (`getConfigFields`,
`resolveConfig`, `getTemplateDependencies`, ...), delegating to the base where v2 behaves the same. Template scripts
do not see this file: the include chain loads `csharp/config.ts`, so a function templates call
(`getTemplateDependencies`, for example) is the base one during templating. Code both sides need goes into an include
that both require and that exports through `if (typeof module !== "undefined") module.exports = …`, as
`includes/v2/netstandard2.ts` does.

`features.ts` replaces `csharp/features.ts` as a whole and starts as a copy of it. `cmd/changeset/apply` bumps the
versions in `templates/templates/<template>/features.ts`, so csharpv2 feature versions move independently of csharp's.
A feature or README section added to `csharp/features.ts` is added here too once v2 implements it.

Changelogs: a changeset for csharpv2 names the `csharpv2` target and writes its entries to `changelogs/csharpv2/`.
Generation reads `changelogs/csharpv2/`, then `changelogs/csharp/`.
The Speakeasy CLI's fallback that builds an SDK pull request's generator changelog without a generation version
report looks entries up under the `gen.lock` key, `csharp`, so it lists v1 entries for a csharpv2 SDK.

Auxiliary files. `includes/auxiliary.ts` redefines `templateAuxiliaryFiles`. It renders every file under
`auxiliary/v2/` (the path is rendered as a template; an empty path is skipped), then a fixed list of
serializer-agnostic base files. The base `auxiliary/` tree is not walked, so a base auxiliary file reaches v2 output
only through that list. To share one more
base file, add a `templateFile(...)` call there and gate any differing lines in the base file with `isCsharpV2`.

## Shared templates and `isCsharpV2`

Files under `../csharp/` render for both versions. When v2 needs different output:

- Gate in the shared file when the difference is small: a namespace, one expression, an attribute, a few lines of an
  otherwise shared function (`{{if isCsharpV2}}…{{else}}…{{end}}` in `.stmpl`, `if (isCsharpV2())` in `.ts`).
- Copy the file into `csharpv2/` when most of it differs (another serializer, another type hierarchy), so neither
  version reads as two programs interleaved.
- The v1 branch renders exactly what v1 rendered before: shipped v1 SDKs must not change.
- A shared `.stmpl` can only name template functions that are registered for both versions. A function registered in
  `includes/v2/` cannot appear in a shared template, not even inside an `isCsharpV2` branch: the template fails to
  parse for v1.
- `{{- if …}}` trims the newline before it. At the start of a file use `{{- if not isCsharpV2 -}}`.
- A file that renders empty is not written: wrapping a whole shared file in a gate removes it from one version's
  output.

## Tests

`csharp/main.ts` templates `tests/Common` and `tests/<test group>` into `Tests/`. Both walks merge `../csharp/tests/`
with `tests/` here, so every shared test also runs for v2. The rules for shared, v1-only and v2-only tests, and for
the `Compat` members that absorb v1/v2 differences, are in [`../csharp/tests/README.md`](../csharp/tests/README.md).
The v2 `Compat` implementation is [`tests/Common/Compat.cs.stmpl`](tests/Common/Compat.cs.stmpl).

## What is emitted

Only the walked directories are copied into generated output: `tests/Common/` and `tests/<test group>/` (into
`Tests/`), `testproject/` (into the usage test project, when one is generated), `testusage/` (into
`testusages/<template>/<test group>/`, in test-group builds) and `auxiliary/v2/` (into the SDK root, path rendered).
Every file in them is emitted except `*.skip` files, empty renders and, without server-sent events, `Utils/Sse/`;
that includes `.md` files (`AnalyzerReleases.*.md` under `auxiliary/v2/` is emitted on
purpose). Top-level `.stmpl` files and `usage/` are rendered only when a job or helper names them. `README.md`,
`template.yaml`, `config.ts`, `features.ts`, `tsconfig.json`, `HIDDEN` and `includes/` are never emitted.

## Checks

- A change under `../csharp/` must leave v1 output unchanged: run `TARGET=review make test-csharp`, then
  `git status --porcelain zSDKs/sdk-csharp` must be empty. Also run `make check-template-csharp`.
- `make check-template-csharpv2` type-checks the TypeScript templates; `npm run format` formats them.
- `TARGET=<variant> make test-csharpv2` regenerates `testSDKs/sdk-csharpv2-<variant>` and tests it;
  `TARGET=<variant> make test-csharpv2-aot` also publishes the usage test project with NativeAOT: run it for changes
  that can affect trimming or AOT.
- `make build-csharpv2-netstandard2` builds variants with `targetFramework: netstandard2.0` for every target
  framework and fails when the SDK build reports any CS0618.
- After adding, renaming or removing a file under `templates/`, run `go generate ./...` (updates
  `templates/perms.go`).

## Rules for template changes

- No reflection-based serialization. Every JSON read or write goes through a `JsonTypeInfo` from the SDK's
  source-generated `JsonSerializerContext` (`Utils/Json/ModelsJsonContext.cs`, metadata-only), resolved through
  `Utils/Json/JsonOptions.cs` (`json-options.cs.stmpl`). A type that is serialized at run time must be declared with
  `[JsonSerializable]` in that context; [`includes/v2/jsoncontext.ts`](includes/v2/jsoncontext.ts) collects them
  (models, request and response bodies and their shapes, union variants and their collection wrappers, JSON form and
  multipart parts, and the framework values `ObjectJsonConverter` resolves when an `object` property holds one: `Uri`,
  `Version`, `HttpStatusCode`, `HttpMethod`, `HttpVersionPolicy` (not on netstandard2.0) and header key/value pairs).
  Operation request and response wrappers, security classes and `HTTPMetadata` are not registered unless a JSON
  payload also uses them. A missing entry compiles and then throws `NotSupportedException` at run time.
- Applications reach the same chain through the public `JsonSerialization.TypeInfoResolver`, with options of their
  own: what `JsonOptions.SerializerOptions` sets at options level (converters, number handling) does not travel with
  it. Union converter factories resolve variant contracts from the caller's options, so a variant formatted by an SDK
  converter (big-integer, decimal, date-time, free-form `object`, NodaTime `LocalDate`) gets a `JsonTypeInfo` built
  over that converter (`unionVariantTypeInfo` in [`includes/v2/jsoncontext.ts`](includes/v2/jsoncontext.ts)) when the
  converter supports its shape (a value or one list/map level, `FormatJsonConverters.CanConvert`); typed additional
  properties pass the same factory to `AdditionalProperties.Install` (`collectAdditionalPropertiesTypes` in
  [`includes/v2/additionalproperties.ts`](includes/v2/additionalproperties.ts)), and properties name a format factory
  only within that shape (`getFormatConverterFactoryName` in
  [`includes/v2/annotations.ts`](includes/v2/annotations.ts)). Deeper properties use the converters on
  `JsonOptions.SerializerOptions`, except big integers and decimals sent as JSON strings. Known limitation: no
  converter keeps the JSON strings of big integers and decimals (`format: string` wire) more than one list or map deep,
  so such properties and additional property values name `UnsupportedFormatJsonConverterFactory<T>`
  (`getUnsupportedFormatConverterFactory`), which throws `NotSupportedException` when a populated value is read or
  written; an absent value, and `null` where the schema allows it, still work (an explicit `null` for a non-nullable
  property is still rejected). The resolver sets the SDK's number handling on SDK object contracts only.
- A converter named in `[JsonConverter]` or in `JsonSourceGenerationOptions.Converters` must be template output, that
  is ordinary source of the SDK project. The System.Text.Json source generator does not see the output of other
  source generators: a converter emitted by a Roslyn generator is reported as SYSLIB1220, the attribute is dropped and
  serialization fails at run time. Enum converters, enum extensions, union converter factories and the date, decimal
  and big-integer converters are therefore templates. Each `<Union>ConverterFactory` has its own file next to its
  model (`union-converter-factory.cs.stmpl`); the `<Union>Converter` it creates is generator output.
- The `<Package>.Generators` project (`auxiliary/v2/{{getGeneratorsTopLevelFolder}}/`) holds the union and
  security source generators. The SDK project references it as an analyzer (`ReferenceOutputAssembly="false"`): it
  runs at build time only and is not part of the package.
- On net8.0 and later the SDK project sets `IsAotCompatible`, `IsTrimmable` and the trim and AOT analyzers. With
  `SPEAKEASY_DEBUG=true` (`isDebug`) it also sets `TreatWarningsAsErrors`, exempting only CS0618 and NU1901–NU1904,
  so any IL2xxx / IL3xxx warning fails the SDK build. The NativeAOT usage test project is always published with
  `-warnaserror`.
- Target frameworks. `dotnetVersion` is `net8.0` or `net10.0`. By default the SDK targets `dotnetVersion` alone and
  the templates emit no `#if`. `targetFramework: net8.0` with `dotnetVersion: net10.0` targets `net8.0` with the
  `LangVersion` of `dotnetVersion`, as in v1. With `targetFramework: netstandard2.0` it targets
  `netstandard2.0;<dotnetVersion>` with `LangVersion` 10.0. Code that must differ per target framework is wrapped in
  `#if NET8_0_OR_GREATER` … `#else` … `#endif`, emitted only in that mode (`{{- if isNetstandard2}}`, see
  `auxiliary/v2/{{getSDKTopLevelFolder}}/Utils/Sse/SseStreamExtensions.cs.stmpl`). Gate only where netstandard2.0
  lacks an API or would raise a warning; the net8.0+ build must keep its full behaviour. The polyfill for a type
  netstandard2.0 lacks (`NotNullIfNotNullAttribute`) is wrapped in `#if NETSTANDARD2_0`.
- CS0618 from `deprecated: true` stays a warning for code that uses the SDK and is never suppressed project-wide.
  SDK code that names a deprecated model or member is wrapped in `#pragma warning disable 0618` / `restore`, so the
  SDK itself builds without CS0618: the enum converter and extension, each operation method and its interface
  declaration (`operationReferencesDeprecated`), each property whose type is or contains a deprecated model
  (`typeReferencesDeprecated`), a union class and its converter factory when a member is deprecated, an error's
  message helper when its message path crosses a deprecated member (`errorMessageReferencesDeprecated`), and each JSON
  context or `JsonOptions` entry for such a type (`jsonTypeReferencesDeprecated`). The union converters and security
  appliers the `<Package>.Generators` project emits disable CS0618 around the whole generated class.
- Keep types internal unless SDK users need them. A converter named in a model's `[JsonConverter]` attribute
  (`<Union>ConverterFactory`, `<Enum>JsonConverter`, `<Enum>OpenEnumConverter`) stays public: an application that
  declares its own `JsonSerializerContext` over SDK models compiles a reference to it in another assembly. Such an
  application gets the SDK's contracts from `JsonSerialization.TypeInfoResolver`, not from public internals. The
  `<Union>Converter` that a `<Union>ConverterFactory` creates is internal. `OptionalNullableJsonConverter<T>`,
  `OptionalNullableJsonConverter<T, TFactory>` and the `Utils` format factories are public only when a model or error
  payload attribute names them, as the converter or as `TFactory` (`stjConverterVisibility` in
  [`includes/v2/annotations.ts`](includes/v2/annotations.ts)).
- Comments in emitted code (`.stmpl` output) are read by SDK users: XML docs describe what a member does, how to use
  it and what it throws. Implementation notes (AOT, source generation, design) belong in the `.ts` templates.

## Differences from v1

What a v2 SDK does differently from the v1 SDK generated from the same spec and `gen.yaml`. Update this list when a
change makes v2 output diverge further from v1. `<Package>` is the configured `packageName`. Switching an existing SDK
from v1 to v2 is a breaking change.

### Configuration

| Key                                      | v1                                                        | v2                                                                                      |
| ---------------------------------------- | --------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `templateVersion`                        | absent                                                    | `v2` selects this template                                                              |
| `dotnetVersion`                          | `net5.0`, `net6.0`, `net8.0`, `net10.0`                   | `net8.0` or `net10.0`                                                                   |
| `targetFramework`                        | any framework up to `dotnetVersion`                       | `netstandard2.0`, `net8.0`, `net10.0` or `dotnetVersion`, up to `dotnetVersion`         |
| `presenceAwareJsonSerialization`         | default `true` for new SDKs                               | fixed `true`                                                                            |
| `optionalNullableScope`                  | `all` or `writable-models`                                | fixed `all`                                                                             |
| `unionStrategy`                          | `left-to-right` or `populated-fields`                     | fixed `populated-fields`                                                                |
| `partialTypes`                           | default `false`                                           | fixed `true`                                                                            |
| `unionImplicitConversions`               | default `false`                                           | fixed `true`                                                                            |
| `enableFormatting`                       | default `true` for new SDKs; `false` runs `dotnet format` | fixed `true`                                                                            |
| `fixes` (`spreadAdditionalProperties`)   | default `true` for new SDKs                               | not an option: additional properties are always written next to the declared properties |
| `preserveUnknownFields`                  | —                                                         | new, default `false`: undeclared JSON fields kept in an `UnknownFields` dictionary      |
| `forwardCompatibleUnionsByDefault: true` | rewritten to `tagged-and-untagged`                        | kept as `true`, same behaviour                                                          |

The keys marked fixed come from `getFixedConfig` in [`config.ts`](config.ts); `getConfigFields` also drops `fixes`.
Fixed keys are not listed in a new `gen.yaml` or in the configuration documentation. A fixed key set to another value
logs one warning (`csharp: unionStrategy "left-to-right" is not supported with templateVersion: v2. Using
"populated-fields".`); generation uses the fixed value and saves `gen.yaml` without the key. Every other `csharp` key
keeps its v1 meaning.

### Build and packaging

- `targetFramework: netstandard2.0`: see Target frameworks under [Rules](#rules-for-template-changes). v1 targeted
  `netstandard2.0` alone with the `LangVersion` of `dotnetVersion`.
- The `<Package>.Generators` analyzer project is new; the package still contains one SDK assembly per target framework.
- The net8.0+ trim and AOT analyzers report reflection-based serialization in hooks or partial classes added to the
  SDK project (IL2026 / IL3050).
- NuGet dependencies:

  | Package                         | v1                                          | v2                                                                |
  | ------------------------------- | ------------------------------------------- | ----------------------------------------------------------------- |
  | `Newtonsoft.Json`               | always                                      | removed                                                           |
  | `System.Text.Json`              | —                                           | netstandard2.0 target only (in-box on net8.0+)                    |
  | `Microsoft.Bcl.AsyncInterfaces` | netstandard2.0 SDKs with server-sent events | netstandard2.0 target only                                        |
  | `NodaTime`                      | always                                      | when `useNodatime` or netstandard2.0, and only with `date` fields |

### Public API

- Serialization. Models carry System.Text.Json attributes (`[JsonPropertyName]`, `[JsonRequired]`,
  `[JsonConverter]`) and are serialized through source-generated contracts.
  `<Package>.Utils.Json.JsonSerialization.Serialize` / `Deserialize<T>` replace `JsonConvert` with the SDK's settings;
  `Deserialize<T>` always validates strictly, also with `schemaValidation: lenient`.
- `JsonSerialization.TypeInfoResolver` resolves SDK models for an application's own `JsonSerializerOptions`, combined
  first: `JsonTypeInfoResolver.Combine(JsonSerialization.TypeInfoResolver, AppJsonContext.Default)`. Combined after the
  application's context, it does not apply to SDK models that context also describes. Reads are strict. What still
  differs from `JsonSerialization`: additional property values other than date-time, big-integer, decimal and NodaTime
  `LocalDate` ones, number members of unions and free-form values inside lists and maps use the options' contracts (no
  numbers from JSON strings, free-form values read as `JsonElement`); properties, union members and additional
  property values with date-time, big-integer, decimal or `LocalDate` values more than one list or map deep use the
  options' contracts too (big integers and `LocalDate` values not read, date-times written in the options' format),
  except big integers and decimals sent as JSON strings in properties and additional property values, which the SDK
  rejects; root values of non-SDK types such as `DateTime` or `decimal` use the options' converters; the options'
  `DefaultIgnoreCondition`, `PropertyNameCaseInsensitive` and `UnmappedMemberHandling` apply to SDK models too, and
  their `NumberHandling` to additional property values and number members of unions that use the options' contracts
  (the SDK's format converters keep their own rules); a `null` union-typed property of an application type throws on
  write unless it is ignored when null.
- Removed `Utilities` members: `GetDefaultJsonSerializerSettings()`, `GetDefaultJsonDeserializerSettings()`,
  `GetDefaultJsonSerializers()`, `GetDefaultJsonDeserializers()`, `GetJsonSerializers()`, `GetJsonDeserializers()`,
  `SerializeJSON()`, `ParseRawToken()`, `IsEnum()`, `IsPrimitive()`, `IsString()`, `IsSameOrSubclass()`,
  `IsUnionWrapper()`, `UnwrapValue()`, `IsOpenEnum()`. Also removed: `AnyDeserializer` and the nested union
  converters (`<Union>.<Union>Converter`).
- Converters. Unions reference a public `<Union>ConverterFactory`, closed enums `<Enum>JsonConverter`, open enums
  `<Enum>OpenEnumConverter`. These and `Utils.LocalDateJsonConverter` are public. `OptionalNullableJsonConverter<T>`,
  `OptionalNullableJsonConverter<T, TFactory>` and the `Utils` factories (`BigIntegerJsonConverterFactory`,
  `BigIntegerStringJsonConverterFactory`, `DecimalJsonConverterFactory`, `DecimalStringJsonConverterFactory`,
  `DateTimeJsonConverterFactory`, `LocalDateJsonConverterFactory`, `UnsupportedFormatJsonConverterFactory<T>`) are
  public only when a model names them; the converters the factories create are internal.
- Internal types. `Utils.Utilities`, `Utils.Retries.Retries` and the `Utils.Sse` types (`SseStreamParser`,
  `SseEvent`, `SseParseException`, `SseStreamExtensions`) are internal. `Utils.Constants` stays public.
- Model namespaces. Models are always under `<Package>.Models`; v1 used the `imports.paths` values as given, so only
  SDKs whose paths are empty or do not start with `Models/` see their namespaces change. `OptionalNullable<T>`,
  `IOptionalNullable` and `IOpenUnion` move from `<Package>.Utils` to `<Package>.Models`.
- Optional nullable fields. With `presenceAwareJsonSerialization` and `optionalNullableScope: all` fixed, every
  optional nullable field is `OptionalNullable<T>`, response-only models included. Assigning `null` sends JSON `null`;
  `OptionalNullable<T>.Absent` omits the field. The `OptionalNullable<T>` → `T?` implicit conversion of
  `writable-models` is gone.
- Server-sent events. Streaming response properties are `IAsyncEnumerable<T>`. `EventStream<T>` (`Next()`,
  `IsClosed`, `Dispose()` / `DisposeAsync()`) and `SseStreamExtensions.AsServerSentEventStream<T>()` are removed; the
  sequence can be enumerated once and disposes the response stream when enumeration ends.
- Open unions. `UnknownRaw` is `System.Text.Json.JsonElement?` (v1: `Newtonsoft.Json.Linq.JToken?`), `CreateUnknown`
  takes a `JsonElement`, and `IOpenUnion` gains `GetUnknownRaw()`.
- Free-form `object` values hold `Dictionary<string, object?>`, `List<object?>`, `long`, `BigInteger` (integers
  outside the `long` range), `double`, `string`, `bool` or `null`, recursively. v1 held a `JObject` for an object and
  a `List<object>` of each element's JSON text for an array. Written values can also be `JsonElement`, `JsonNode`,
  `JsonDocument`, other dictionaries and lists, framework scalars and SDK models; `DateTime` values are written in UTC
  (`Unspecified` taken as UTC). A value of any other type, such as an application class or an anonymous object, throws
  `NotSupportedException` (v1 serialized it by reflection): convert it to a `JsonElement` first with
  `JsonSerializer.SerializeToElement` and a `JsonTypeInfo<T>` from the application's own source-generated
  `JsonSerializerContext` (the reflection overloads are not available under NativeAOT).
- Additional properties. Free-form `additionalProperties` (`true` or `{}`) generates
  `Dictionary<string, JsonElement>? AdditionalProperties` (v1: `Dictionary<string, object>`); typed ones keep
  `Dictionary<string, T>?`. Each value is read and written with the SDK's converter for date-time, big-integer,
  decimal and NodaTime `LocalDate` values (as a value or in one list or map), otherwise with the contract of `T`. The
  property is `[JsonIgnore]`:
  `JsonSerialization`, `JsonSerialization.TypeInfoResolver` and the SDK's requests and responses handle it, a
  `JsonSerializer` call with other resolvers does not. A `default(JsonElement)` entry cannot be written.
- `ShouldSerialize<Property>()` methods are no longer generated.
- `System.Text.Json.JsonSerializer` with other options or contexts, without `JsonSerialization.TypeInfoResolver`
  combined first, applies the converters named on models, but not what the SDK registers on its own options:
  free-form `object` handling, rejection of explicit `null` for non-nullable fields, numbers read from JSON strings
  and the big-integer, decimal, date-time and NodaTime `LocalDate` converters for values more than one list or map
  deep.
- Cancellation. Operation methods, `ISpeakeasyHttpClient.SendAsync` and the `HookContext` constructor take
  `CancellationToken cancellationToken = default` (v1: `CancellationToken? cancellationToken = null`), and
  `HookContext.CancellationToken` is a `CancellationToken`. A custom HTTP client implements
  `SendAsync(HttpRequestMessage request, CancellationToken cancellationToken = default)`.
- Error classes. Response fields are read through `Payload`. The `[Obsolete]` copies of each field on the exception
  class (`<Error>.<Field>`, `MessageP`) are not generated.
- `SDKConfig` is a sealed class with settable properties (v1: a struct with public fields), and `new SDK(null)`
  throws `ArgumentNullException`. The SDK runs the `ISDKInitHook`s on a copy of the `SDKConfig` it is built with,
  server variables included: hook edits stay out of the caller's object, and later edits to that object do not
  reach the SDK. A hook that returns null throws `InvalidOperationException`. The copy keeps the caller's `Hooks`
  registry: SDKs built from one `SDKConfig` share their hooks; `SDKBuilder.Build()` gives each SDK its own.
- `SDK.SDKConfiguration`, `HookContext.SDKConfiguration` and the sub-SDK constructors use `SDKConfiguration`, a
  read-only view with the same members as `SDKConfig` (v1: the `SDKConfig` struct). Its properties have no setter
  and `ServerVariables` is read-only, so server variables of a built SDK cannot change: build another SDK.
  `Hooks` is the SDK's registry, so hooks can still be registered after construction. Code that stores
  `SDKConfiguration` in an `SDKConfig` variable or parameter uses `var` or the `SDKConfiguration` type instead.
- Closed enums. `<Enum>Extension.ToEnum(value)` is a static method (v1: an extension method on `string` or `long`),
  and enum members no longer carry `[JsonPropertyName]`; the enum converter maps wire values.
- Union type tags. Each `<Union>Type` value, including `Null` and the unknown member, is one cached instance:
  repeated access and `FromString` return the same object, and `Value` is get-only (v1: a new instance per access).

### Runtime behaviour

- Responses are validated for presence: a missing required field or an explicit `null` for a non-nullable field
  raises `ResponseValidationException` (v1 accepted both when `presenceAwareJsonSerialization` was `false`). The inner
  exception of a body that cannot be deserialized is a `System.Text.Json.JsonException`.
- Requests are validated for presence too: serializing a model whose required, non-nullable property is `null` throws
  `JsonException`, so the operation fails before the request is sent. v1 sent the request without the property.
- Schema constants are validated on read: a property with a `const` accepts only that JSON value, and `null` only when
  the property is nullable. A required constant must be present. A lenient SDK (`schemaValidation: lenient`) falls
  back to the constant's value. v1 accepted any value. Date, date-time, decimal, float and big-integer constants
  written as JSON keep the schema's spelling, so a model reads back what it writes. Date-time constants sent as query
  or header parameters use the ordinary UTC parameter formatting (`2024-01-02T03:04:05.0000000Z`).
- Undiscriminated unions are always resolved by scoring the fields present in the payload. A payload v1 assigned to
  the first member that deserialized (`left-to-right`) may resolve to another member.
- Property names are matched case-sensitively on read: a JSON field whose name differs from the schema's only in case
  is not bound to the property; it is ignored, or kept in `UnknownFields` with `preserveUnknownFields`. v1 matched
  names ignoring case.
- String open enums read only JSON strings: a number or boolean token is rejected. v1 read it as its text (`1` as
  `"1"`, `true` as `"true"`).
- Form-encoded (`application/x-www-form-urlencoded`) arrays with `explode: true` repeat the field name for each item
  (`tags=a&tags=b`), as OpenAPI `style: form` defines. v1 appended `[]` to a field name with more than one value
  (`tags[]=a&tags[]=b`) and not to a one-item array (`tags=a`).
- JSON strings are written with System.Text.Json's relaxed escaping: non-ASCII text and `<`, `>`, `&`, `'`, `+` are
  written as is, as in v1. Characters outside the Basic Multilingual Plane (emoji), U+007F, space separators other
  than U+0020 (such as U+00A0), U+FEFF, private-use and unassigned code points are written as `\uXXXX` escapes; v1
  wrote them as is. Both escape characters below U+0020, U+0085, U+2028 and U+2029.
- An additional-properties key equal to a declared property's JSON name, ignoring case, is dropped on read; on write
  the declared property wins. v1 bound a case-variant key to the declared property.
- With `preserveUnknownFields`, an `UnknownFields` entry whose key is a declared property's JSON name is written in
  place of that property, which is then not written or checked for presence.
- Server-sent events, cancellation: the operation's `CancellationToken` cancels the enumeration. On net8.0 and later a
  pending read is interrupted (`TaskCanceledException`). On netstandard2.0 a pending read is raced against the token:
  when the token wins, the stream reader is disposed and `OperationCanceledException` is thrown. A read that completes
  at the same moment as the cancellation can be observed first: a line is then discarded and the cancellation thrown,
  while the end of the stream ends the enumeration normally.
- Server-sent events, read errors: an I/O error while the stream is read is thrown from the enumeration as an
  `IOException`. v1 ended the stream without an exception.
- Date-time values: a `DateTime` of kind `Unspecified`, and a date-time default without an offset, is sent as UTC
  with the same date and time; v1 treated it as local time, so the instant sent depended on the machine's time
  zone. Reads accept ISO 8601 date-time text only
  (`2024-01-02`, `2024-01-02T03:04:05`, with optional fraction and `Z` or offset; `T` and `Z` in either case); v1 also
  accepted other formats such as `1/2/2024`.

Unchanged apart from model namespaces: the SDK class and sub-SDKs, `SDKBuilder`, operation signatures other than the
cancellation token, request and response envelopes, hook interfaces and `SDKHooks`, retries, closed enum `Value()`
extensions, union factories and implicit conversions, and the members of `OptionalNullable<T>`.

## Known limitations

- A discriminator value, open-enum value or API key parameter name containing `"` or `\` is emitted unescaped in a C#
  string literal: the SDK can fail to compile, or the value can change (`a\b` becomes `a` and a backspace).
- A union member whose property is named `Index` is skipped by the union source generators while its converter
  factory still passes a contract for it, and the SDK does not compile.
- JSON request bodies are always sent as `application/json`; a declared media type such as
  `application/merge-patch+json` is not used. v1 sent the declared type for operations that also take parameters.
- An optional, non-nullable constant equal to its type's default value (`false`, `0`, the first enum member) is never
  written. v1 wrote it.
- Pagination reads the next cursor as the cursor parameter's type, the page count as an integer and the next URL as a
  string. A response that sends another JSON type (a number cursor for a string parameter, a page count as a JSON
  string) throws when the next page is requested. v1 converted between them.
- In an undiscriminated union of scalars, a JSON string that holds a number (`"123"`) can select the integer member,
  because numbers are also read from JSON strings.
- When a union variant declares typed additional properties, union selection counts each additional key as one
  undeclared property without scoring its value against `T`. A value that does not match `T` still fails when that
  variant is deserialized.
- A constant property that is required and has a `default` is read as optional, and a nullable constant read as
  `null` keeps its constant value.
