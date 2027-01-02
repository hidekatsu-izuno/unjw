#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
case "$release" in
    17) main=RandomDeprecatedProbe ;;
    21|25) main=RandomWrapperProbe ;;
    *) echo "RandomGenerator requires Java 17 or later" >&2; exit 1 ;;
esac
probes=("$main" RandomDistributionProbe)
if (( release >= 22 )); then probes+=(EquiDoublesProbe); fi
if [[ ${1:-} == --methods ]]; then probes=(RandomMethodsProbe); fi
for main in "${probes[@]}"; do
    mkdir "$work/$main"
    javac --release "$release" -d "$work/$main" "tests/fixtures/$main.java"
    jar cfe "$work/probe.jar" "$main" -C "$work/$main" .
    "$java" -jar "$work/probe.jar" >"$work/expected"
    "$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
    "$cli" run "$work/probe.wasm" >"$work/actual"
    if [[ $main == RandomMethodsProbe ]]; then
        # Reflection does not specify the order of declared methods.
        LC_ALL=C sort -o "$work/expected" "$work/expected"
        LC_ALL=C sort -o "$work/actual" "$work/actual"
    fi
    diff -u "$work/expected" "$work/actual"
    echo "PASS $main (Java $release)"
done
