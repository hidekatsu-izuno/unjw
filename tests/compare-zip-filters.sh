#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac -Xlint:-options --release 8 -d "$work/classes" tests/fixtures/ZipFilterProbe.java
jar cfe "$work/app.jar" ZipFilterProbe -C "$work/classes" .
mkdir "$work/data"
"$java" -jar "$work/app.jar" >"$work/reference"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
run_filter() {
    "$cli" run --allow-dir "$work/data::/data" "$work/app.wasm" -- "$@"
}
run_filter >"$work/actual"
diff -u "$work/reference" "$work/actual"
"$java" -jar "$work/app.jar" "$work/data/java.z" write
run_filter /data/wasm.z write
"$java" -jar "$work/app.jar" "$work/data/wasm.z" >"$work/from-wasm"
run_filter /data/java.z >"$work/from-java"
diff -u "$work/from-wasm" "$work/from-java"
echo "PASS ZipFilterProbe (Java $version)"
