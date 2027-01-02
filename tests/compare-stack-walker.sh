#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -g -d "$work/classes" tests/fixtures/StackWalkerProbe.java
jar cfe "$work/app.jar" StackWalkerProbe -C "$work/classes" .
if (( $# == 0 )); then set -- 25 11; fi
for release in "$@"; do
    args=()
    if (( release >= 22 )); then args+=(drop); fi
    "${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" "${args[@]}" > "$work/ref"
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" -- "${args[@]}" > "$work/out" || { cat "$work/out"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS StackWalker (Java $release)"
done
