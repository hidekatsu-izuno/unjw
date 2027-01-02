#!/usr/bin/env bash
# Compare output and report the size of the same probes with each CLI supplied.
set -euo pipefail
cd "$(dirname "$0")/.."
if (( $# == 0 )); then set -- "${UNJW_CLI:-target/debug/unjw}"; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work" tests/fixtures/{AccessSize,ManifestAccessProbe}.java
for probe in AccessSize launch.ManifestAccessProbe; do
    jar cfe "$work/app.jar" "$probe" -C "$work" "${probe//.//}.class"
    args=(java.lang jdk.internal.misc java.util absent)
    java -jar "$work/app.jar" "${args[@]}" >"$work/reference"
    for cli in "$@"; do
        "$cli" wasm "$work/app.jar" -o "$work/app.wasm"
        "$cli" run "$work/app.wasm" -- "${args[@]}" >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        printf '%s %s %s bytes\n' "$cli" "$probe" "$(wc -c <"$work/app.wasm")"
    done
done
