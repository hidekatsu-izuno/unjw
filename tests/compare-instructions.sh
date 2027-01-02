#!/usr/bin/env bash
# Compare instruction factories and classfile decoding against Java 25.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for probe in InstructionProbe CodeModelProbe InstructionMemberProbe SignatureArgumentProbe; do
    debug=()
    if [[ $probe == CodeModelProbe ]]; then debug=(-g); fi
    javac --release 25 "${debug[@]}" -d "$work/$probe" "tests/fixtures/$probe.java"
    if [[ -f "$work/$probe/$probe\$Sample.class" ]]; then
        cp "$work/$probe/$probe\$Sample.class" "$work/$probe/$probe.bin"
    fi
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    "$java" -jar "$work/app.jar" >"$work/expected"
    "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/$probe.wasm"
    "$cli" run "$work/$probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java 25)"
done
