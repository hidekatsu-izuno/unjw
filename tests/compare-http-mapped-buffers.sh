#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -Xlint:-options -d "$work/classes" tests/fixtures/HttpMappedBuffersProbe.java
jar cfe "$work/app.jar" HttpMappedBuffersProbe -C "$work/classes" .
mkdir "$work/data"
printf '###café\r\nline2##' >"$work/data/body"
python3 tests/fixtures/cross_image_http.py "$java" -jar "$work/app.jar" "$work/data/body" >"$work/ref"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
python3 tests/fixtures/cross_image_http.py "$cli" run --allow-dir "$work/data::/data" "$work/app.wasm" -- /data/body >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS HttpMappedBuffersProbe (Java $version)"
