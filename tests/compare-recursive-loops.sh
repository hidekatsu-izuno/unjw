#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 17 -d "$work/classes" tests/fixtures/RecursiveLoopsProbe.java
jar cfe "$work/app.jar" RecursiveLoopsProbe -C "$work/classes" .
"${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" > "$work/reference"
UNJW_TRACE_OPTIMIZATIONS=1 "$cli" wasm --java-version 17 "$work/app.jar" -o "$work/app.wasm" 2> "$work/trace" || {
    cat "$work/trace" >&2
    exit 1
}
cat "$work/trace"
grep -aq 'filter-bytes' "$work/app.wasm"
grep -aq 'fill-byte-stride' "$work/app.wasm"
"$cli" run "$work/app.wasm" > "$work/result"
diff -u "$work/reference" "$work/result"
for name in recursive-entry byte-stride byte-filter byte-filter-int byte-filter-direct; do
    grep -qx "unjw optimize $name" "$work/trace" || { echo "Missing optimization $name" >&2; exit 1; }
done
echo "PASS recursive initialization, frames, strided fills and filtered scans"
