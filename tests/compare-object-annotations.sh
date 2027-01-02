#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=ObjectStreamAnnotationProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
"$java" -jar "$work/app.jar" write >"$work/java.ser"
"$java" -jar "$work/app.jar" <"$work/java.ser" >"$work/expected"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
"$cli" run "$work/app.wasm" <"$work/java.ser" >"$work/read"
diff -u "$work/expected" "$work/read"
"$cli" run "$work/app.wasm" -- write >"$work/wasm.ser"
"$java" -jar "$work/saved.jar" <"$work/wasm.ser" >"$work/roundtrip"
diff -u "$work/expected" "$work/roundtrip"
"$java" -jar "$work/saved.jar" inspect <"$work/wasm.ser" >"$work/hooks"
"$cli" run "$work/app.wasm" -- inspect <"$work/java.ser" >"$work/inspect"
diff -u "$work/hooks" "$work/inspect"
cmp "$work/java.ser" "$work/wasm.ser"
echo "PASS $probe (Java $version)"
