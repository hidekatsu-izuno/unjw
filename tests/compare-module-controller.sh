#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work" tests/fixtures/ModuleControllerProbe.java
jar cfe "$work/app.jar" ModuleControllerProbe -C "$work" ModuleControllerProbe.class
"${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" > "$work/ref"
if (( $# == 0 )); then set -- 25 11; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out" || { cat "$work/out"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS ModuleLayer.Controller (Java $release)"
done
