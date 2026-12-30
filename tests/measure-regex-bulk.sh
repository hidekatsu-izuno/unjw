#!/usr/bin/env bash
# Use tools/low-load and reuse the same Wasm for both measurements.
set -euo pipefail
cd "$(dirname "$0")/.."
work=${1:?provide a benchmark directory}
mkdir -p "$work"
cli=target/debug/unjw
if [[ ! -e $work/bulk.wasm ]]; then
    javac --release 8 -Xlint:-options -d "$work" tests/fixtures/RegexBulkProbe.java
    jar cfe "$work/bulk.jar" RegexBulkProbe -C "$work" RegexBulkProbe.class
    "$cli" wasm --java-version 25 "$work/bulk.jar" -o "$work/bulk.wasm"
fi
wc -c "$cli" "$work/bulk.wasm" >&2
for pass in 1 2 3; do
    "$cli" run "$work/bulk.wasm" -- bench
done
