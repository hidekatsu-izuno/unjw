#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for probe in SerializedNavigableProbe SerializedSequencedProbe SerializedSingletonMapProbe \
        SerializedListsProbe SerializedAccumulatorsProbe SerializedImmutableMapsProbe; do
    release=8
    if [[ $probe == SerializedSequencedProbe ]]; then release=21; fi
    if [[ $probe == SerializedImmutableMapsProbe ]]; then release=10; fi
    javac --release "$release" -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    for java in "$@"; do
        version=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
        if (( version < release )); then continue; fi
        "$java" -jar "$work/app.jar" emit >"$work/java.ser"
        "$java" -jar "$work/app.jar" read <"$work/java.ser" >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run "$work/app.wasm" -- read <"$work/java.ser" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        "$cli" run "$work/app.wasm" -- emit >"$work/wasm.ser"
        "$java" -jar "$work/app.jar" read <"$work/wasm.ser" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        cmp "$work/java.ser" "$work/wasm.ser"
        echo "PASS $probe (Java $version)"
    done
done
