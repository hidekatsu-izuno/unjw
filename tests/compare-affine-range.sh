#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 17 -d "$work/classes" tests/fixtures/AffineRangeProbe.java
jar cfe "$work/app.jar" AffineRangeProbe -C "$work/classes" .
UNJW_TRACE_OPTIMIZATIONS=1 "$cli" compile --java-version 25 "$work/app.jar" -o "$work/app.wasm" 2>"$work/compile.log" || {
    cat "$work/compile.log" >&2
    exit 1
}
cat "$work/compile.log"
[[ $(grep -cx 'unjw optimize int-affine-sum' "$work/compile.log") == 3 ]]
[[ $(grep -cx 'unjw optimize int-range' "$work/compile.log") == 2 ]]
java -jar "$work/app.jar" >"$work/expected"
for limit in 1 4; do
    "$cli" run --max-cpus "$limit" "$work/app.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS affine and nonlinear integer ranges (limit $limit)"
done
