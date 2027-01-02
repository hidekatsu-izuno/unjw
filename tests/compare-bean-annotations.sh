#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work/classes" tests/fixtures/BeanAnnotationsProbe.java tests/fixtures/beanconstants/*.java
jar cfe "$work/app.jar" BeanAnnotationsProbe -C "$work/classes" .
release=${1:-25}
"${UNJW_REFERENCE_JAVA:-java}" -Djava.awt.headless=true -jar "$work/app.jar" > "$work/ref"
target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
target/debug/unjw run "$work/app.wasm" > "$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS Bean annotations (Java $release)"
