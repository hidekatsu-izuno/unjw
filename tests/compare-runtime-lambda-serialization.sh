#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
java=${UNJW_REFERENCE_JAVA:-java}
probe=RuntimeLambdaSerializationProbe
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/runtime-lambdas/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/jdk.output"
tail -n 1 "$work/jdk.output" >"$work/jdk.stream"
"$java" -jar "$work/app.jar" "$(cat "$work/jdk.stream")" >"$work/expected"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "" "$work/app.wasm" -- >"$work/wasm.output" || { cat "$work/wasm.output"; exit 1; }
diff -u <(sed '$d' "$work/jdk.output") <(sed '$d' "$work/wasm.output")
tail -n 1 "$work/wasm.output" >"$work/wasm.stream"
"$java" -jar "$work/app.jar" "$(cat "$work/wasm.stream")" >"$work/actual"
diff -u "$work/expected" "$work/actual"
for producer in jdk wasm; do
    "$cli" run --allow-dir "" "$work/app.wasm" -- "$(cat "$work/$producer.stream")" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
done
echo "PASS $probe (Java $version, both directions)"
