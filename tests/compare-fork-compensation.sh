#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probes=(ForkCancelDrainProbe)
if (( release >= 11 )); then probes+=(ForkCompensationProbe ForkPressureProbe); fi
for probe in "${probes[@]}"; do
    minimum=11
    if [[ $probe == ForkCancelDrainProbe ]]; then minimum=8; fi
    javac --release "$minimum" -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
    "$java" -jar "$work/$probe.jar" >"$work/expected"
    "$cli" compile --java-version "$release" "$work/$probe.jar" -o "$work/$probe.wasm"
    mv "$work/$probe.jar" "$work/$probe.original.jar"
    "$cli" run "$work/$probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $release)"
done
