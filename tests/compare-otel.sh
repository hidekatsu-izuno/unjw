#!/usr/bin/env bash
# Reference classpath needs opentelemetry-{api,common,context} 1.68.0.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
cp=${UNJW_OTEL_CLASSPATH:?Set UNJW_OTEL_CLASSPATH to the reference jars}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [[ -n ${1:-} && ( $1 != *Probe || $1 == */* || ! -f tests/fixtures/otel/$1.java ) ]]; then
    echo "Unknown probe: $1" >&2
    exit 2
fi
for src in tests/fixtures/otel/*Probe.java; do
    probe=$(basename "$src" .java)
    if [[ -n ${1:-} && $probe != "$1" ]]; then continue; fi
    javac --release 8 -Xlint:-options -cp "$cp" -d "$work/$probe" "$src"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    "$java" -cp "$work/app.jar:$cp" "$probe" >"$work/reference"
    "$cli" wasm --enable-opentelemetry --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" >"$work/actual" || {
        diff -u "$work/reference" "$work/actual" || true
        exit 1
    }
    diff -u "$work/reference" "$work/actual"
    echo "PASS $probe (Java $release)"
done
