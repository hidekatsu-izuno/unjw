#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work/classes" tests/fixtures/ModuleTextProbe.java
jar cfe "$work/app.jar" ModuleTextProbe -C "$work/classes" .
"${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" >"$work/expected"
cli=${UNJW_CLI:-target/debug/unjw}
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run "$work/app.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo 'PASS module descriptor and directive text'
