#!/usr/bin/env bash

# build-csharpv2-netstandard2.sh
#
# Generates csharpv2 variants with `targetFramework: netstandard2.0` from their
# test spec, config and hooks, then builds the SDK project for every target
# framework with warnings as errors, except CS0618 and NU1901-NU1904. Fails when
# the SDK build reports any CS0618. Tests are neither built nor run. Overwrites
# ./testSDKs/sdk-csharpv2-<variant> and removes ./testusages/csharpv2/<variant>
# and ./testprojects/csharpv2/sdk-csharpv2-<variant>.
#
# Usage:
#   ./build-csharpv2-netstandard2.sh <variant...>

set -euo pipefail
IFS=$'\n\t'

readonly SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" &>/dev/null && pwd)"
source "${SCRIPT_DIR}/utils.sh"
ensure_license_election

readonly WARNINGS_NOT_AS_ERRORS="CS0618;NU1901;NU1902;NU1903;NU1904"
readonly BUILD_LOG="build-netstandard2.log"

function fail() {
    print_msg_with_ctx "${FAIL_ICON} {red}{bold}$1{reset}" "variant=$2"
    exit 1
}

function check_no_cs0618() {
    local -r variant="$1"
    local -r log="$2"

    [[ -f "${log}" ]] || fail "${BUILD_LOG} not written" "${variant}"

    if grep -q 'warning CS0618' "${log}"; then
        grep 'warning CS0618' "${log}" | sed -E 's/ \[[^]]*\]$//' | sort -u
        fail "SDK build reports CS0618 in ${BUILD_LOG}" "${variant}"
    fi

    print_msg_with_ctx "${SUCCESS_ICON} {green}{bold}SDK build reports no CS0618{reset}" "variant=${variant}"
}

function build_variant() {
    local -r variant="$1"
    local -r sdk_dir="./testSDKs/sdk-csharpv2-${variant}"

    EXTRA_ARGS="--skip-compile" "${SCRIPT_DIR}/build-target.sh" csharpv2 "${variant}"
    run_cmd go run ./cmd/regen -l csharpv2 --skip-compile \
        --set csharp.targetFramework=netstandard2.0 "${sdk_dir}"

    local sdk_project
    sdk_project="$(cd "${sdk_dir}" && find . -name '*.csproj' ! -name '*.Generators.csproj' \
        ! -path '*/Tests/*' ! -path '*/bin/*' ! -path '*/obj/*' | sed 's#^\./##' | sort)"
    [[ -n "${sdk_project}" ]] || fail "SDK project not found" "${variant}"
    [[ "${sdk_project}" != *$'\n'* ]] || fail "Several SDK projects found: ${sdk_project//$'\n'/, }" "${variant}"

    local net_tfm
    net_tfm="$(sed -nE 's#.*<TargetFrameworks>netstandard2\.0;([^<]+)</TargetFrameworks>.*#\1#p' "${sdk_dir}/${sdk_project}")"
    [[ -n "${net_tfm}" ]] || fail "${sdk_project} does not target netstandard2.0" "${variant}"

    print_msg_with_ctx "${BUILD_ICON} {green}{bold}Building netstandard2.0 SDK{reset}" "variant=${variant}|project=${sdk_project}"
    (cd "${sdk_dir}" && dotnet build "${sdk_project}" -c Debug -warnaserror "-warnNotAsError:${WARNINGS_NOT_AS_ERRORS}" \
        -nodeReuse:false "-flp:logfile=${BUILD_LOG};warningsonly;verbosity=minimal")

    check_no_cs0618 "${variant}" "${sdk_dir}/${BUILD_LOG}"
}

for variant in "$@"; do
    if [[ "${variant}" == "review" || ! -d "./tests/config/${variant}/csharpv2" ]]; then
        print_msg_with_ctx "${SKIP_ICON} {yellow}{bold}Skipping netstandard2.0 build{reset}" "variant=${variant}"
        continue
    fi
    build_variant "${variant}"
done
