#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for probe in NullGuardProbe NullParameterProbe LoopGuardProbe NullFallbackProbe; do
    release=8
    if [[ $probe == NullFallbackProbe ]]; then release=11; fi
    javac -Xlint:-options --release "$release" -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/probe.jar" "$probe" -C "$work/$probe" .
    java -jar "$work/probe.jar" > "$work/reference"
    for target in 8 11 17 21 25; do
        if ((target < release)); then continue; fi
        "$cli" wasm --java-version "$target" "$work/probe.jar" -o "$work/probe.wasm"
        "$cli" run "$work/probe.wasm" > "$work/actual"
        diff -u "$work/reference" "$work/actual"
        echo "PASS $probe (Java $target)"
    done
done
