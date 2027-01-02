#!/usr/bin/env bash
# Compare headless JavaBeans context membership, services and archive resources.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- 25; fi
for probe in BeanContextProbe BeanContextResourceProbe BeanContextTransferProbe BeanContextPersistenceProbe; do
    javac --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    mkdir -p "$work/$probe/fixtures"
    printf '\000\377' >"$work/$probe/fixtures/context.bin"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    "$java" -Djava.awt.headless=true -jar "$work/app.jar" >"$work/expected"
    for version in "$@"; do
        "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/$probe.wasm"
        "$cli" run "$work/$probe.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
    done
done
