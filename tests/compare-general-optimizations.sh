#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac -encoding UTF-8 --release 17 -d "$work/classes" tests/fixtures/GeneralOptimizationsProbe.java
jar cfe "$work/app.jar" GeneralOptimizationsProbe -C "$work/classes" .
"${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" > "$work/reference"
for release in 17 25; do
    UNJW_TRACE_OPTIMIZATIONS=1 "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm" 2> "$work/trace" || {
        cat "$work/trace" >&2
        exit 1
    }
    cat "$work/trace"
    "$cli" run "$work/app.wasm" > "$work/result"
    diff -u "$work/reference" "$work/result"
    grep -qx 'unjw optimize fixed-decimal' "$work/trace"
    grep -qx 'unjw optimize resolved-cast' "$work/trace"
    grep -qx 'unjw optimize private-arrays' "$work/trace"
    grep -qx "unjw optimize private-unroll" "$work/trace"
    grep -qx "unjw optimize private-columns" "$work/trace"
    grep -qx "unjw optimize tree-fold" "$work/trace"
    grep -qx "unjw optimize array-init" "$work/trace"
    echo "PASS private arrays, fixed decimals, dispatch, list iterators, UTF-8 (Java $release)"
done
