// @ts-ignore
require("../config.ts");

/** Returns the minimum version of each crate the generated SDK depends on. */
// @ts-ignore
function cargoDependencyVersions(): Record<string, string> {
  // @ts-ignore
  const deps = getTemplateDependencies();
  return {
    base64: deps.base64.version,
    bytes: deps.bytes.version,
    chrono: deps.chrono.version,
    futuresCore: deps["futures-core"].version,
    jiff: deps.jiff.version,
    rustDecimal: deps.rust_decimal.version,
    time: deps.time.version,
    httpdate: deps.httpdate.version,
    reqwest: deps.reqwest.version,
    serde: deps.serde.version,
    serdeJson: deps.serde_json.version,
    tokio: deps.tokio.version,
  };
}
