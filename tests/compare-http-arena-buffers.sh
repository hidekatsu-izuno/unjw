#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -d "$work/classes" tests/fixtures/Http{Mapped,Arena}BuffersProbe.java
jar cfe "$work/app.jar" HttpArenaBuffersProbe -C "$work/classes" .
python3 tests/fixtures/cross_image_http.py "$java" --enable-native-access=ALL-UNNAMED -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
python3 tests/fixtures/cross_image_http.py "$cli" run "$work/app.wasm" -- >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS HttpArenaBuffersProbe (Java 25)"
