#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
if (( release < 9 )); then echo "SKIP ScannerPipelineProbe (requires Java 9)"; exit 0; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 9 -Xlint:-options -d "$work/classes" tests/fixtures/ScannerPipelineProbe.java
jar cfe "$work/probe.jar" ScannerPipelineProbe -C "$work/classes" .
"$java" -jar "$work/probe.jar" >"$work/expected"
"$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
mv "$work/probe.jar" "$work/original.jar"
"$cli" run "$work/probe.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS ScannerPipelineProbe (Java $release)"
