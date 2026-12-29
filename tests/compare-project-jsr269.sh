#!/usr/bin/env bash
# Run the build-time JSR 269 differential suite with a single shared CLI.
# JDK 25 builds the fixtures and serves as the reference compiler only.
set -euo pipefail
cd "$(dirname "$0")/.."
build=()
compare=()
if [[ $(uname -s) == Linux ]]; then
    build=(tools/low-load)
    compare=(tools/low-load --test cli)
fi
if [[ ${1:-} == --no-build ]]; then
    shift
    [[ -x target/debug/unjw ]] || { echo "Missing target/debug/unjw" >&2; exit 1; }
else
    "${build[@]}" cargo build --offline --locked --bin unjw
fi
failures=()
compare_case() {
    local script=$1 result
    shift
    echo "RUN $script $*"
    if "${compare[@]}" bash "$script" "$@"; then
        return 0
    else
        result=$?
    fi
    # Never continue after a disk guard rejection or an interrupted command.
    if (( result == 75 || result >= 128 )) || [[ ${UNJW_KEEP_GOING:-0} != 1 ]]; then
        exit "$result"
    fi
    failures+=("$script $*")
    echo "FAIL $script $* ($result)" >&2
}
if (( $# == 0 )); then set -- 8 11 17 21 25; fi
for release in "$@"; do
    tests=(model module-view package-members deferred annotation-paths annotation-values types type-kinds owner-types method-types visitors class-round errors diagnostics messager element-positions filer-names filer-lifecycle filer-rounds filer-sources rounds round-search)
    if (( release >= 11 )); then tests+=(modules filer-inputs default-module); fi
    if (( release >= 17 )); then tests+=(record-annotations records); fi
    for test in "${tests[@]}"; do
        compare_case "tests/compare-project-$test.sh" "$release"
    done
done
# Project-level checks exercise packaging, isolation and the embedded compiler.
compare_case tests/compare-project-processors.sh
compare_case tests/check-project-no-jdk.sh
if (( ${#failures[@]} )); then
    printf 'FAILED %s\n' "${failures[@]}" >&2
    exit 1
fi
