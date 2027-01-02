#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac -encoding UTF-8 --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/LoaderRootProbe.java
cd "$work"
dir="deployment/content/settings/dir name"
mkdir -p "$dir" runtime
printf A >"$dir/value.txt"
printf B >"$dir/name%20.txt"
printf C >"$dir/hash#.txt"
printf X >deployment/content/settings/outside.txt
printf 'Class-Path: content/\n' >manifest
jar cfem deployment/app.jar LoaderRootProbe manifest -C classes .
"$java" -jar deployment/app.jar >ref
"$cli" wasm --java-version "$version" deployment/app.jar -o app.wasm
mv deployment saved
"$cli" run --allow-dir runtime::. app.wasm >out || { cat out; exit 1; }
diff -u ref out
echo "PASS LoaderRootProbe (Java $version)"
