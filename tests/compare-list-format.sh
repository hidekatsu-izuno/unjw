#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -Xlint:-options -d "$work/classes" tests/fixtures/ListFormatProbe.java
jar cfe "$work/app.jar" ListFormatProbe -C "$work/classes" .
java -jar "$work/app.jar" > "$work/ref"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS java.text.ListFormat (Java $release)"
done
