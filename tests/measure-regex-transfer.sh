#!/usr/bin/env bash
# Use tools/low-load and the same work directory for before and after.
set -euo pipefail
cd "$(dirname "$0")/.."
work=${1:?provide a benchmark directory}
mkdir -p "$work"
cli=target/debug/unjw
if [[ ! -e $work/transfer.wasm ]]; then
    javac --release 17 -d "$work" tests/fixtures/RegexTransferBench.java
    jar cfe "$work/transfer.jar" RegexTransferBench -C "$work" RegexTransferBench.class
    "$cli" wasm --java-version 25 "$work/transfer.jar" -o "$work/transfer.wasm"
fi
wc -c "$cli" "$work/transfer.wasm" >&2
for pass in 1 2 3; do
    "$cli" run "$work/transfer.wasm" -- "${@:2}"
done
