#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
compare() {
    local probe=$1 version=$2
    local work="$root/$probe"
    mkdir -p "$work"
    javac --release "$version" -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
    jar cfe "$work/probe.jar" "$probe" -C "$work/classes" .
    "$java" -jar "$work/probe.jar" >"$work/expected"
    "$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
    mv "$work/probe.jar" "$work/original.jar"
    "$cli" run "$work/probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $release)"
}
compare RegexSplitStreamProbe 8
if (( release >= 9 )); then
    compare RegexResultsProbe 9
    compare RegexResultSplitProbe 9
    compare RegexFunctionProbe 9
fi
if (( release >= 20 )); then
    compare RegexNamesProbe 20
fi
