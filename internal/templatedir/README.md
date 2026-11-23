# Template inheritance

A template directory `templates/templates/<template>/` can declare a `template.yaml`:

```yaml
baseTemplate: csharp           # overlay on another template
additionalSearchPaths:         # extra lookup locations
  - go
```

Without `template.yaml` the template is standalone. A `baseTemplate` or search path that does not exist fails template loading.
A `template.yaml` that does not parse also fails. Inheritance is one level deep: the base template's own
`template.yaml` is not read (only changelog folders follow the chain).

With `baseTemplate`, the template is an overlay on the base template. The code calls it the primary template
(`Config.PrimaryTemplate`); this document calls it the overlay template. An overlay that is a template version is named
`<target><templateVersion>` (`csharpv2`); entry scripts and `HIDDEN` are described in
[`docs/target-interface.md`](../../docs/target-interface.md). `additionalSearchPaths` adds lookup locations without
inheriting any file (see [`additionalSearchPaths`](#additionalsearchpaths)).

## Lookup resolution

The overlay template is sparse: a file at the same relative path as a base file replaces it, and a file the overlay
template does not have falls back to the base.

| Lookup                                                                                                   | Resolution                                                                                                                                      |
| -------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Template engine: `templateFile`, `templateString`, `require`, entry scripts (`main.ts`, `standalone.ts`) | first match in: overlay, base, each `additionalSearchPaths` entry, `templates/templates/common`, then the path as given                         |
| `getDirectoryFiles(dir)` and `templateDirectory(dir, out)`                                               | the files of `dir` in the base and in the overlay, merged; on the same relative path the overlay file wins; an error if `dir` exists in neither |
| `directoryExists(dir)`                                                                                   | true if `dir` exists in the overlay or in the base                                                                                              |
| `copy(src, out)`                                                                                         | `src` from the overlay if it exists there, else from the base                                                                                   |
| Executor scripts (`config.ts`, `features.ts`, `exclusions.ts`)                                           | the overlay file if present, else the base file (one file, never merged)                                                                        |
| Changelogs (`changelogs/`)                                                                               | the template's own changelog folders, then those of its base template                                                                           |

The loader and the resolution rules live in [`templatedir.go`](templatedir.go); executor scripts resolve through
`resolveTemplateScript` in [`internal/executor/executor.go`](../executor/executor.go).

Directory walks are how tests and other emitted directories are inherited. A template whose output is empty or
whitespace only is not written, so an overlay drops a base file from its output by replacing it with a file that
renders nothing. `templateDirectory` skips `*.skip` files, but an overlay `x.stmpl.skip` has another path than the
base `x.stmpl` and does not hide it.

## `require`

This section covers `require` in template scripts (the template engine). Executor scripts run in a separate
runtime whose `require` resolves a relative path against the requiring file only, with no search locations.

`require(path)` first resolves `path` against the template engine locations above. Only if nothing matches does it
resolve `path` relative to the requiring script, using the path that script was itself required by. Consequences:

- A root-relative `require` (`includes/includes.ts`) picks the overlay file when one exists at that path.
- A base script required through an explicit `../<base>/...` path resolves its relative `require`s inside the base
  directory: a same-name file next to it in the overlay does not replace them.
- Root locations are tried first, so a top-level file named like a relative include is loaded in its place:
  `require("./models.ts")` in a base include loads a top-level `models.ts` of the overlay if there is one. Do not name
  a top-level `.ts` file of the overlay after a base include.
- A script reached through a relative `require` is known by the path as written (`./v2/models.ts`). A relative
  `require` inside it resolves against `v2/`, not `includes/v2/`, and fails: require every include from one root
  script.

All template scripts share one JavaScript scope. A function declared again by a script that runs later replaces the
earlier declaration, also for callers in base files. Declarations are hoisted: a function declared in the script that
requires the base chain exists before the base chain runs and is then replaced by the base declaration, so overrides
go in a script required after the base chain. Go template functions are different: `registerTemplateFunc` stores the
function value it is given (redefining the JavaScript function later does not change what templates call) and fails if
the name is taken. To change one, call `unregisterTemplateFunc(name)` and then
`registerTemplateFunc(name, fn)`.

## `additionalSearchPaths`

Its entries are directory names under `templates/templates/`. They only add locations to the template engine lookup:
`cli` lists `go`, so `cli` scripts can `require` `go` helpers and read `go` templates by path. Directory walks, `copy`
and the executor ignore them, so nothing of `go` is emitted unless a `cli` script names the path.

## Example: csharpv2 on csharp

`csharpv2/template.yaml` contains `baseTemplate: csharp`:

- `csharpv2` has no `main.ts`; the `require("includes/includes.ts")` of `csharp/main.ts` loads
  `csharpv2/includes/includes.ts`, which requires the base chain (`../csharp/includes/includes.ts`), then its own
  includes.
- `csharpv2/union.cs.stmpl` replaces `csharp/union.cs.stmpl`.
- `csharpv2/config.ts` replaces `csharp/config.ts` for the executor and requires it as a module.
- `tests/Common/` is emitted from both directories, merged.

Details: [csharpv2 README](../../templates/templates/csharpv2/README.md).
