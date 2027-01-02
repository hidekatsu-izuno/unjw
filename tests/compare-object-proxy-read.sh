#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=ObjectStreamProxyReadProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -jar "$work/app.jar" write >"$work/java.ser"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    for mode in default hook reject invalid-handler; do
        "$java" -jar "$work/app.jar" "$mode" <"$work/java.ser" >"$work/expected"
        "$cli" run "$work/app.wasm" -- "$mode" <"$work/java.ser" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
    done
    "$cli" run "$work/app.wasm" -- write >"$work/wasm.ser"
    cmp "$work/java.ser" "$work/wasm.ser"
    "$java" -jar "$work/app.jar" hook <"$work/java.ser" >"$work/expected"
    "$java" -jar "$work/app.jar" hook <"$work/wasm.ser" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $version)"
done
