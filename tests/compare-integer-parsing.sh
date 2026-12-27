#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
for main in IntegerParsingProbe UnsignedIntegerProbe IntegerWrapperProbe; do
    javac --release 25 -d "$work/$main" "tests/fixtures/$main.java"
    jar cfe "$work/app.jar" "$main" -C "$work/$main" .
    java -jar "$work/app.jar" >"$work/reference"
    "$cli" compile --java-version 25 "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS $main"
done
