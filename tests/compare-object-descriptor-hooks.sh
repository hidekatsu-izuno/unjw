#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=ObjectDescriptorHookProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
for mode in marked compact legacy missing; do
    "$java" -jar "$work/app.jar" write "$mode" >"$work/java.ser"
    "$java" -jar "$work/app.jar" read "$mode" <"$work/java.ser" >"$work/reference"
    "$cli" run "$work/app.wasm" -- write "$mode" >"$work/wasm.ser"
    cmp "$work/java.ser" "$work/wasm.ser"
    "$cli" run "$work/app.wasm" -- read "$mode" <"$work/java.ser" >"$work/read"
    diff -u "$work/reference" "$work/read"
    "$java" -jar "$work/app.jar" read "$mode" <"$work/wasm.ser" >"$work/roundtrip"
    diff -u "$work/reference" "$work/roundtrip"
    echo "PASS $probe (Java $version, $mode)"
done
