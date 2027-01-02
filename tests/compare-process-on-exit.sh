#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work" tests/fixtures/ProcessOnExitProbe.java
jar cfe "$work/app.jar" ProcessOnExitProbe -C "$work" ProcessOnExitProbe.class
timeout 20s java -jar "$work/app.jar" > "$work/ref"
if (( $# == 0 )); then set -- 25 11; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    timeout 180s target/debug/unjw run --allow-process "cat=$(type -P cat)" "$work/app.wasm" > "$work/out" || { cat "$work/out"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS Process.onExit and ProcessHandle.onExit (Java $release)"
done
