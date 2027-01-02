#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=ObjectStreamRuntimeProxyProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
cache_args=()
if [[ ${1:-} == --check-aot-cache ]]; then
    cache_args=(--aot-cache-dir "$work/cache")
    snapshot() {
        stat -c '%n %i %s %y' "$work/cache"/*.cwasm
    }
fi
for first in 0 1; do
    "$java" -jar "$work/app.jar" write "$first" >"$work/java.ser"
    "$java" -jar "$work/app.jar" read <"$work/java.ser" >"$work/expected"
    "$cli" run "${cache_args[@]}" "$work/app.wasm" -- write "$first" >"$work/wasm.ser"
    cmp "$work/java.ser" "$work/wasm.ser"
    "$java" -jar "$work/app.jar" read <"$work/wasm.ser" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    "$cli" run "${cache_args[@]}" "$work/app.wasm" -- read <"$work/java.ser" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    if [[ ${1:-} == --check-aot-cache ]]; then
        # The main module alone would leave only one entry. Each interface
        # order needs its own factory, reusable in a fresh process.
        snapshot >"$work/cold"
        test "$(wc -l <"$work/cold")" -ge "$((first + 2))"
        "$cli" run "${cache_args[@]}" "$work/app.wasm" -- write "$first" >"$work/warm.ser"
        cmp "$work/java.ser" "$work/warm.ser"
        "$cli" run "${cache_args[@]}" "$work/app.wasm" -- read <"$work/warm.ser" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        snapshot >"$work/warm"
        diff -u "$work/cold" "$work/warm"
        echo "PASS AOT reuse (order $first, $(wc -l <"$work/warm") artifacts)"
    fi
done
echo "PASS $probe (Java $version)"
