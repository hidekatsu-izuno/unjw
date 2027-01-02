#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -Xlint:-options -d "$work/classes" tests/fixtures/HttpRequestViewsProbe.java
jar cfe "$work/app.jar" HttpRequestViewsProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
"$cli" run "$work/app.wasm" >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS HttpRequestViewsProbe (Java $version)"
if (( version >= 17 )); then
    javac --release 17 -d "$work/filtered" tests/fixtures/HttpFilteredHeadersProbe.java
    jar cfe "$work/filtered.jar" HttpFilteredHeadersProbe -C "$work/filtered" .
    "$java" -jar "$work/filtered.jar" >"$work/ref"
    "$cli" wasm --java-version "$version" "$work/filtered.jar" -o "$work/filtered.wasm"
    mv "$work/filtered.jar" "$work/filtered-saved.jar"
    "$cli" run "$work/filtered.wasm" >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS HttpFilteredHeadersProbe (Java $version)"
fi
