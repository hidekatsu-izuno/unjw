#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes" "$work/ref" "$work/out"
javac --release 25 -d "$work/classes" tests/fixtures/XmlCatalogProbe.java
jar cfe "$work/app.jar" XmlCatalogProbe -C "$work/classes" .
(cd "$work/ref" && "$java" -jar ../app.jar) > "$work/expected"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "$work/out::." "$work/app.wasm" > "$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS XmlCatalogProbe (Java 25)"
