#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac -parameters --release 25 -d "$work/classes" tests/fixtures/MethodParametersAttributeProbe.java
jar cfe "$work/app.jar" MethodParametersAttributeProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "" "$work/app.wasm" >"$work/actual"
diff -u "$work/ref" "$work/actual"
echo "PASS MethodParametersAttributeProbe"
