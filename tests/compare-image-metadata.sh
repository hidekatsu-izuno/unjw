#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for probe in ImageMetadataNodeProbe ImageMetadataFormatProbe ImageMetadataProbe; do
    javac --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    if [[ "$probe" == ConstantInstructionProbe ]]; then
        cp "$work/$probe/$probe\$Literals.class" "$work/$probe/$probe.bin"
    fi
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    "$java" -jar "$work/app.jar" >"$work/expected"
    "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java 25)"
done
