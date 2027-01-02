#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -Xlint:-options -d "$work/classes" tests/fixtures/{HttpCustomCharsetProbe,CustomReaderProbe}.java
mkdir -p "$work/classes/META-INF/services"
printf "%s\n" 'CustomReaderProbe$Provider' > "$work/classes/META-INF/services/java.nio.charset.spi.CharsetProvider"
jar cfe "$work/app.jar" HttpCustomCharsetProbe -C "$work/classes" .
server=()
if [[ ${1:-} == --loopback ]]; then
    server=(python3 tests/fixtures/http_keep_alive.py)
fi
"${server[@]}" "$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
"${server[@]}" "$cli" run "$work/app.wasm" -- >"$work/out" || { cat "$work/out"; exit 1; }
diff -u "$work/ref" "$work/out"
echo "PASS HttpCustomCharsetProbe (Java $version)"
