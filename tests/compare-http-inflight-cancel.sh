#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -Xlint:-options -d "$work/classes" tests/fixtures/HttpInflightCancelProbe.java
jar cfe "$work/app.jar" HttpInflightCancelProbe -C "$work/classes" .
python3 tests/fixtures/http_inflight_cancel.py "$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
python3 tests/fixtures/http_inflight_cancel.py "$cli" run "$work/app.wasm" -- >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS HttpInflightCancelProbe (Java $version)"
