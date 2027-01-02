#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for probe in ThreadInspectionProbe ThreadGroupTreeProbe; do
    javac --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    java -jar "$work/app.jar" > "$work/expected" 2>"$work/expected.trace"
    "$cli" wasm --java-version "${UNJW_JAVA_VERSION:-25}" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" > "$work/actual" 2>"$work/actual.trace"
    diff -u "$work/expected" "$work/actual"
    diff -u "$work/expected.trace" "$work/actual.trace"
    echo "PASS $probe"
done
