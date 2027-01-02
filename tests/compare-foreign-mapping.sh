#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/ref" "$work/out"
javac --release 25 -d "$work/classes" tests/fixtures/ForeignMappingProbe.java
jar cfe "$work/app.jar" ForeignMappingProbe -C "$work/classes" .
(cd "$work/ref" && "$java" --enable-native-access=ALL-UNNAMED -jar ../app.jar) >"$work/expected"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "$work/out::." "$work/app.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
cmp "$work/ref/mapped.bin" "$work/out/mapped.bin"
echo "PASS ForeignMappingProbe (Java 25)"
