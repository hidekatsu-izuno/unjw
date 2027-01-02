#!/usr/bin/env bash
# Compare TLS configuration without opening a network connection.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for probe in SniPatternProbe SslSocketFactoryProbe HttpClientSslParametersProbe; do
    javac --release 25 -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    "$java" -jar "$work/app.jar" >"$work/expected"
    "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/$probe.wasm"
    "$cli" run "$work/$probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java 25)"
done
