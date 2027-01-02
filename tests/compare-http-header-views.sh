#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=HttpHeaderViewsProbe
runner=()
if [[ ${1:-} == --loopback ]]; then
    probe=HttpHeadersProbe
    runner=(python3 tests/fixtures/cross_image_http.py)
fi
javac --release 11 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
"${runner[@]}" "$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
"${runner[@]}" "$cli" run "$work/app.wasm" -- >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS $probe (Java $version)"
