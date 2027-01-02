#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for probe in NetIdnProbe NetCacheProbe; do
    minimum=8
    if [[ $probe == NetCacheProbe ]]; then minimum=17; fi
    javac --release "$minimum" -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    java -jar "$work/app.jar" > "$work/ref"
    for release in "${@:-25}"; do
        if (( release < minimum )); then continue; fi
        target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
        target/debug/unjw run "$work/app.wasm" > "$work/out"
        diff -u "$work/ref" "$work/out"
        echo "PASS $probe (Java $release)"
    done
done
