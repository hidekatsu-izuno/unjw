#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -d "$work/classes" benchmarks/ByteFilterBench.java
jar cfe "$work/filter.jar" ByteFilterBench -C "$work/classes" .
target/debug/unjw wasm --java-version 17 "$work/filter.jar" -o "$work/filter.wasm"
grep -aq 'filter-bytes' "$work/filter.wasm"
java -jar "$work/filter.jar" > "$work/reference"
target/debug/unjw run "$work/filter.wasm" > "$work/result"
diff -u <(cut -d' ' -f1-2 "$work/reference") <(cut -d' ' -f1-2 "$work/result")
echo 'bytes checksum OpenJDK_ns unjw_ns'
paste "$work/reference" <(cut -d' ' -f3 "$work/result")
