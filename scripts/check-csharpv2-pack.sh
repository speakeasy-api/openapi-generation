#!/usr/bin/env bash

# check-csharpv2-pack.sh
#
# Packs a generated csharpv2 SDK from its solution and fails unless:
#   - the solution packs into exactly one .nupkg, the SDK package, with a bundled readme
#   - the package holds only <assembly>.dll and <assembly>.xml in lib/<tfm>/ for each SDK target
#     framework: no other assembly, no analyzers/ folder
#   - each nuspec dependency group lists exactly the expected dependencies, plus System.Text.Json
#     and Microsoft.Bcl.AsyncInterfaces in the netstandard2.0 group only
#   - projects restoring the package from a local feed build for every package target framework,
#     and for net8.0 when the package has netstandard2.0 but no net8.0 asset; executables run
#
# Usage:
#   ./check-csharpv2-pack.sh <sdk_dir> [<expected dependency id>...]

set -euo pipefail
IFS=$'\n\t'

readonly SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" &>/dev/null && pwd)"
source "${SCRIPT_DIR}/utils.sh"

readonly WARNINGS_NOT_AS_ERRORS="NETSDK1138;NU1901;NU1902;NU1903;NU1904"

[[ $# -ge 1 && -d "$1" ]] || { echo "Usage: $0 <sdk_dir> [<expected dependency id>...]" >&2; exit 1; }
readonly SDK_DIR="$(cd -- "$1" && pwd)"
readonly SDK_NAME="$(basename "${SDK_DIR}")"
shift

WORK_DIR="$(mktemp -d)"
readonly WORK_DIR
trap 'rm -rf "${WORK_DIR}"' EXIT
readonly FEED="${WORK_DIR}/feed"

function fail() {
    print_msg_with_ctx "${FAIL_ICON} {red}{bold}Package check failed{reset}" "sdk=${SDK_NAME}" >&2
    printf '  - %s\n' "$@" >&2
    exit 1
}

SOLUTION="$(find "${SDK_DIR}" -maxdepth 1 \( -name '*.sln' -o -name '*.slnx' \))"
SDK_PROJECT="$(find "${SDK_DIR}" -name '*.csproj' -not -name '*.Generators.csproj' \
    -not -path "${SDK_DIR}/Tests/*" -not -path '*/bin/*' -not -path '*/obj/*')"
[[ -f "${SOLUTION}" && -f "${SDK_PROJECT}" ]] || fail "expected one solution and one SDK project: ${SOLUTION//$'\n'/ } ${SDK_PROJECT//$'\n'/ }"
readonly SOLUTION SDK_PROJECT

dotnet msbuild "${SDK_PROJECT}" -p:Configuration=Release -getProperty:PackageId -getProperty:AssemblyName \
    -getProperty:TargetFramework -getProperty:TargetFrameworks >"${WORK_DIR}/properties.json"

print_msg_with_ctx "${BUILD_ICON} {blue}{bold}Packing SDK{reset}" "sdk=${SDK_NAME}|solution=$(basename "${SOLUTION}")"
# Test SDKs treat warnings as errors; NuGet pack warnings such as NU5123 (long docs/ paths) must not fail the pack.
(cd "${SDK_DIR}" && dotnet pack "${SOLUTION}" -c Release -o "${FEED}" -m:1 -nodeReuse:false -p:TreatWarningsAsErrors=false) \
    >"${WORK_DIR}/pack.log" 2>&1 || { cat "${WORK_DIR}/pack.log"; fail "dotnet pack failed"; }

python3 - "${FEED}" "${WORK_DIR}" "$@" <<'PY' || fail "package contents differ from expectations"
import json, pathlib, sys, zipfile
import xml.etree.ElementTree as ET

feed, work_dir, *expected = sys.argv[1:]
properties = json.loads(pathlib.Path(work_dir, "properties.json").read_text())["Properties"]
tfms = [t.strip() for t in (properties["TargetFrameworks"] or properties["TargetFramework"]).split(";") if t.strip()]
failures = []

nupkgs = sorted(pathlib.Path(feed).glob("*.nupkg"))
if len(nupkgs) != 1:
    sys.exit(f"  - expected only the SDK package, found {' '.join(p.name for p in nupkgs) or 'none'}")
package = zipfile.ZipFile(nupkgs[0])
entries = [e for e in package.namelist() if not e.endswith("/")]
nuspec = ET.fromstring(package.read(next(e for e in entries if "/" not in e and e.endswith(".nuspec"))))
ns = {"n": nuspec.tag[1:].split("}")[0]}
metadata = nuspec.find("n:metadata", ns)
package_id = metadata.findtext("n:id", namespaces=ns)
if package_id != properties["PackageId"]:
    failures.append(f"package {package_id}, expected {properties['PackageId']}")
readme = metadata.findtext("n:readme", namespaces=ns)
if not readme or readme not in entries:
    failures.append(f"readme {readme!r} not bundled")

lib = {}
for entry in entries:
    parts = entry.split("/")
    if parts[0] == "lib":
        lib.setdefault(parts[1], set()).add("/".join(parts[2:]))
    elif parts[0] == "analyzers" or entry.endswith(".dll"):
        failures.append(f"unexpected {entry}")
    if parts[-1].startswith(f"{properties['PackageId']}.Generators."):
        failures.append(f"source generator file bundled: {entry}")
expected_lib = {tfm: {f"{properties['AssemblyName']}.dll", f"{properties['AssemblyName']}.xml"} for tfm in tfms}
if lib != expected_lib:
    failures.append(f"lib/ holds {sorted(lib.items())}, expected {sorted(expected_lib.items())}")

groups = {
    group.get("targetFramework"): {d.get("id").lower(): d.get("id") for d in group.findall("n:dependency", ns)}
    for group in metadata.findall("n:dependencies/n:group", ns)
}
for tfm in tfms:
    name = ".NETStandard" + tfm[len("netstandard"):] if tfm.startswith("netstandard") else tfm
    netstandard2_only = ["System.Text.Json", "Microsoft.Bcl.AsyncInterfaces"] if tfm == "netstandard2.0" else []
    wanted = {d.lower(): d for d in expected + netstandard2_only}
    actual = groups.pop(name, {})
    failures += [f"{name}: dependency {wanted[d]} missing" for d in sorted(wanted.keys() - actual.keys())]
    failures += [f"{name}: unexpected dependency {actual[d]}" for d in sorted(actual.keys() - wanted.keys())]
failures += [f"unexpected dependency group {name}" for name in sorted(groups)]

if failures:
    sys.exit("\n".join(f"  - {f}" for f in failures))
pathlib.Path(work_dir, "package.txt").write_text("\n".join([package_id, metadata.findtext("n:version", namespaces=ns), *tfms]))
PY

package_id="$(sed -n 1p "${WORK_DIR}/package.txt")"
package_version="$(sed -n 2p "${WORK_DIR}/package.txt")"
target_frameworks="$(tail -n +3 "${WORK_DIR}/package.txt")"
print_msg_with_ctx "${SUCCESS_ICON} {green}{bold}Package contents match expectations{reset}" \
    "package=${package_id}|version=${package_version}|frameworks=${target_frameworks//$'\n'/;}"

consumer_frameworks="${target_frameworks}"
if grep -qx netstandard2.0 <<<"${target_frameworks}" && ! grep -qx net8.0 <<<"${target_frameworks}"; then
    consumer_frameworks+=$'\nnet8.0'
fi
readonly CONSUMER_TFMS="${consumer_frameworks//$'\n'/;}"
readonly CONSUMER_DIR="${WORK_DIR}/consumer"
mkdir -p "${CONSUMER_DIR}"

cat >"${CONSUMER_DIR}/Consumer.csproj" <<EOF
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <TargetFrameworks>${CONSUMER_TFMS}</TargetFrameworks>
    <OutputType Condition="'\$(TargetFramework)' != 'netstandard2.0'">Exe</OutputType>
    <LangVersion>latest</LangVersion>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <WarningsNotAsErrors>${WARNINGS_NOT_AS_ERRORS}</WarningsNotAsErrors>
    <RestoreSources>${FEED};https://api.nuget.org/v3/index.json</RestoreSources>
    <RestorePackagesPath>${WORK_DIR}/packages</RestorePackagesPath>
  </PropertyGroup>
  <ItemGroup>
    <Compile Remove="Program.cs" Condition="'\$(TargetFramework)' == 'netstandard2.0'" />
    <PackageReference Include="${package_id}" Version="${package_version}" />
  </ItemGroup>
</Project>
EOF
printf 'return await Consumer.Run();\n' >"${CONSUMER_DIR}/Program.cs"
# The namespace root of every csharpv2 SDK is its package id.
cat >"${CONSUMER_DIR}/Consumer.cs" <<EOF
using ${package_id}.Utils;
using ${package_id}.Utils.Retries;

public static class Consumer {
  static async IAsyncEnumerable<RetryConfig> Single() { await Task.Yield(); yield return new RetryConfig(RetryConfig.RetryStrategy.NONE); }

  public static async Task<int> Run() {
    var streams = typeof(RetryConfig).Assembly.GetExportedTypes().SelectMany(type => type.GetProperties())
      .Count(p => p.PropertyType.IsGenericType && p.PropertyType.GetGenericTypeDefinition() == typeof(IAsyncEnumerable<>));
    await foreach (var config in Single()) {
      Console.WriteLine(\$"version: {Constants.SdkVersion}, retries: {config.Strategy}, IAsyncEnumerable properties: {streams}");
    }
    return 0;
  }
}
EOF

print_msg_with_ctx "${BUILD_ICON} {blue}{bold}Building package consumers{reset}" "sdk=${SDK_NAME}|frameworks=${CONSUMER_TFMS}"
(cd "${CONSUMER_DIR}" && dotnet build -c Release -nodeReuse:false) >"${CONSUMER_DIR}/build.log" 2>&1 \
    || { cat "${CONSUMER_DIR}/build.log"; fail "consumer build failed"; }
for tfm in ${consumer_frameworks}; do
    [[ "${tfm}" == netstandard* ]] && continue
    (cd "${CONSUMER_DIR}" && dotnet run -c Release --no-build -f "${tfm}") || fail "consumer ${tfm}: run failed"
done

print_msg_with_ctx "${SUCCESS_ICON} {green}{bold}Package consumers build and run{reset}" "sdk=${SDK_NAME}|frameworks=${CONSUMER_TFMS}"
