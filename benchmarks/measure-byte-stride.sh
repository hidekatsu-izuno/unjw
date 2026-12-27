#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -d "$work/classes" benchmarks/ByteStrideBench.java
jar cfe "$work/stride.jar" ByteStrideBench -C "$work/classes" .
target/debug/unjw wasm --java-version 17 "$work/stride.jar" -o "$work/stride.wasm"
grep -aq 'fill-byte-stride' "$work/stride.wasm"
java -jar "$work/stride.jar" > "$work/reference"
target/debug/unjw run "$work/stride.wasm" > "$work/result"
diff -u <(cut -d' ' -f1-3 "$work/reference") <(cut -d' ' -f1-3 "$work/result")
for run in reference result; do
    echo "$run: stride writes hash short_bound_ns full_bound_ns"
    cat "$work/$run"
done
