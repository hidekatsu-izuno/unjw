#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -d "$work" tests/fixtures/EnumDescriptorProbe.java
jar cfe "$work/app.jar" EnumDescriptorProbe -C "$work" EnumDescriptorProbe.class -C "$work" 'EnumDescriptorProbe$State.class' -C "$work" 'EnumDescriptorProbe$State$1.class'
java -jar "$work/app.jar" > "$work/ref"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS Enum.EnumDesc (Java $release)"
done
