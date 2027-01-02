#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
probe=GlyphVectorProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/$probe.jar" "$probe" -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -Djava.awt.headless=true -jar "$work/$probe.jar" >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
    "$cli" run --allow-dir "" "$work/$probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    "$cli" run --allow-dir "" "$work/$probe.wasm" -- short-transforms >"$work/short"
    diff -u "$work/expected" "$work/short"
    echo "PASS $probe (Java $version)"
done
