#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/RmiReferenceProbe.java
jar cfe "$work/app.jar" RmiReferenceProbe -C "$work/classes" .
java -jar "$work/app.jar" write > "$work/java.ser"
java -jar "$work/app.jar" read < "$work/java.ser" > "$work/expected"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" -- write > "$work/wasm.ser"
    cmp "$work/java.ser" "$work/wasm.ser"
    java -jar "$work/app.jar" read < "$work/wasm.ser" > "$work/out"
    diff -u "$work/expected" "$work/out"
    target/debug/unjw run "$work/app.wasm" -- read < "$work/java.ser" > "$work/out"
    diff -u "$work/expected" "$work/out"
    echo "PASS RMI application RemoteRef serialization (Java $release)"
done
