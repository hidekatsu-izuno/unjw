#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 17 -d "$work/classes" tests/fixtures/CompilerLeafProbe.java
jar cfe "$work/app.jar" CompilerLeafProbe -C "$work/classes" .
"${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" >"$work/reference"
UNJW_TRACE_OPTIMIZATIONS=1 "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm" 2> "$work/trace" || {
    cat "$work/trace" >&2
    exit 1
}
cat "$work/trace"
"$cli" run "$work/app.wasm" >"$work/result"
diff -u "$work/reference" "$work/result"
for name in arena-alloc integer-leaf group-int; do
    grep -qx "unjw optimize $name" "$work/trace" || { echo "Missing optimization $name" >&2; exit 1; }
done
# Unary, binary and ternary leaves qualify. The division must keep its frame.
[[ $(grep -cx 'unjw optimize integer-leaf' "$work/trace") == 3 ]]
# Both the numbered and the no-argument group call must be recognized.
[[ $(grep -cx 'unjw optimize group-int' "$work/trace") -ge 2 ]]
echo "PASS compiler leaves and regex groups"
