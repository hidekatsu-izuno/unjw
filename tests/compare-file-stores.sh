#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/FileStoresProbe.java
jar cfe "$work/app.jar" FileStoresProbe -C "$work/classes" .
mkdir "$work/a" "$work/b"
"$java" -jar "$work/app.jar" "$work/a" >"$work/expected"
"$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "$work/a::/data" --allow-dir "$work/b::/cache" "$work/app.wasm" -- /data isolated >"$work/actual"
diff -u "$work/expected" "$work/actual"
"$cli" run --allow-dir "" "$work/app.wasm" >"$work/empty"
grep -qx empty "$work/empty"
echo "PASS FileStoresProbe (Java $version)"
