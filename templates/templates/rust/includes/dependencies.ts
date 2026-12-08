// @ts-ignore
require("../config.ts");

/** Returns the minimum version of each crate the generated SDK depends on. */
// @ts-ignore
function cargoDependencyVersions(): Record<string, string> {
  // @ts-ignore
  const deps = getTemplateDependencies();
  return {
    httpdate: deps.httpdate.version,
    reqwest: deps.reqwest.version,
    serde: deps.serde.version,
    serdeJson: deps.serde_json.version,
    tokio: deps.tokio.version,
  };
}
