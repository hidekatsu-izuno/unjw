#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
javac --release 25 -d "$work/classes" tests/fixtures/LangCoreProbe.java
jar cfe "$work/app.jar" LangCoreProbe -C "$work/classes" .
"${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" > "$work/ref"
target/debug/unjw wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
target/debug/unjw run "$work/app.wasm" > "$work/out" || { cat "$work/out"; exit 1; }
diff -u "$work/ref" "$work/out"
echo "PASS java.lang core (Java 25)"
