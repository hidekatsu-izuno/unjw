#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac -encoding UTF-8 --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/LoaderFileConnectionProbe.java
cd "$work"
mkdir -p deployment/content/config runtime
printf ABC >deployment/content/config/value.txt
printf DEFG >'deployment/content/config/new name.txt'
printf HI >'deployment/content/config/hash#$.txt'
printf JK >'deployment/content/config/name%20.txt'
printf LM >'deployment/content/config/東京.txt'
printf XYZ >live.txt
touch -t 202306011234.56 deployment/content/config/* deployment/content/config live.txt
printf 'Class-Path: content/\n' >manifest
jar cfem deployment/app.jar LoaderFileConnectionProbe manifest -C classes .
"$java" -jar deployment/app.jar >ref
"$cli" wasm --java-version "$version" deployment/app.jar -o app.wasm
mv deployment saved
mv live.txt runtime/
"$cli" run --allow-dir runtime::. app.wasm >out || { cat out; exit 1; }
diff -u ref out
echo "PASS LoaderFileConnectionProbe (Java $version)"
