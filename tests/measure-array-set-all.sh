#!/usr/bin/env bash
# Run through tools/low-load. Compare two standalone applications, including
# the cost of linking ForkJoinPool in an otherwise small guest.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
for mode in builtin split; do
    src=tests/fixtures/ArraySetAllCost.java
    if [[ $mode == builtin ]]; then
        sed '/BEGIN split/,/END split/c\        Arrays.parallelSetAll(a, f);' "$src" > "$work/ArraySetAllCost.java"
        src=$work/ArraySetAllCost.java
    fi
    javac --release 8 -Xlint:-options -d "$work/$mode" "$src"
    jar cfe "$work/$mode.jar" ArraySetAllCost -C "$work/$mode" .
    "$cli" wasm --java-version 25 "$work/$mode.jar" -o "$work/$mode.wasm"
    echo "$mode wasm bytes $(wc -c < "$work/$mode.wasm")"
done
for repeat in 1 2 3; do
    for mode in builtin split; do
        echo "$mode run $repeat"
        timeout 30s "$cli" run "$work/$mode.wasm"
    done
done
