#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# Run all probes by default or select a single fixture before the release list.
case ${1:-} in
    MatcherRegionProbe|ArenaNullProbe|ArenaHandleProbe|ArrayLoopProbe|StagedLoopProbe) probes=("$1"); shift ;;
    *) probes=(MatcherRegionProbe ArenaNullProbe ArenaHandleProbe ArrayLoopProbe StagedLoopProbe) ;;
esac
if (( $# == 0 )); then set -- 25; fi
for probe in "${probes[@]}"; do
    classes="$work/$probe"
    javac --release 8 -Xlint:-options -d "$classes" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$classes" .
    "${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" >"$work/ref"
    for version in "$@"; do
        "${UNJW_CLI:-target/debug/unjw}" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "${UNJW_CLI:-target/debug/unjw}" run "$work/app.wasm" >"$work/out"
        diff -u "$work/ref" "$work/out"
        echo "PASS $probe (Java $version)"
    done
done
