#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/LoaderFileCloseProbe.java
cd "$work"
mkdir -p deployment/content/config runtime
printf ABC >deployment/content/config/value.txt
printf XYZ >live.txt
printf 'Class-Path: content/\n' >manifest
jar cfem deployment/app.jar LoaderFileCloseProbe manifest -C classes .
"$java" -jar deployment/app.jar >ref
"$cli" wasm --java-version "$version" deployment/app.jar -o app.wasm
mv deployment saved
mv live.txt runtime/
"$cli" run --allow-dir runtime::. app.wasm >out
diff -u ref out
echo "PASS LoaderFileCloseProbe (Java $version)"
