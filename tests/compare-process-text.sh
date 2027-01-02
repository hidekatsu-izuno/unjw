#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export LC_ALL=C.UTF-8
javac --release 17 -d "$work" tests/fixtures/ProcessTextProbe.java
jar cfe "$work/app.jar" ProcessTextProbe -C "$work" ProcessTextProbe.class
timeout 15s java -jar "$work/app.jar" > "$work/ref"
if (( $# == 0 )); then set -- 17 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    timeout 180s target/debug/unjw run "$work/app.wasm" --allow-process "cat=$(type -P cat)" > "$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS Process character streams (Java $release)"
done
