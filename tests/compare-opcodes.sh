#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probes=(OpcodeProbe ConstantInstructionProbe PoolValuesProbe HandleKindProbe SymbolicHandleProbe ClassAttributeProbe)
if [[ ${1:-} == --pool-values ]]; then probes=(PoolValuesProbe); fi
if [[ ${1:-} == --handle-kinds ]]; then probes=(HandleKindProbe); fi
if [[ ${1:-} == --symbolic-handles ]]; then probes=(SymbolicHandleProbe); fi
if [[ ${1:-} == --class-attributes ]]; then probes=(ClassAttributeProbe); fi
for probe in "${probes[@]}"; do
    javac --release 25 -d "$work/$probe" "tests/fixtures/$probe.java"
    if [[ "$probe" == ConstantInstructionProbe || "$probe" == PoolValuesProbe ]]; then
        cp "$work/$probe/$probe\$Literals.class" "$work/$probe/$probe.bin"
    elif [[ "$probe" == ClassAttributeProbe ]]; then
        cp "$work/$probe/$probe\$Parent.class" "$work/$probe/parent.bin"
        cp "$work/$probe/$probe.class" "$work/$probe/outer.bin"
    fi
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    "$java" -jar "$work/app.jar" >"$work/expected"
    "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java 25)"
done
