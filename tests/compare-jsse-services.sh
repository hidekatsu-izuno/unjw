#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {sub(/^1\./,"",$3); print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probes=(JsseBuiltinSelectionProbe)
if [[ ${1:-} != --builtin ]]; then probes+=(JsseServicesProbe JsseManagerProviderProbe); fi
for probe in "${probes[@]}"; do
    javac -Xlint:-options --release 8 -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    "$java" -jar "$work/app.jar" >"$work/ref"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" >"$work/out" || { cat "$work/out"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS $probe (Java $version)"
done
