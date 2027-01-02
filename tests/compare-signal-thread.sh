#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# The Java 8 symbol archive omits the internal packages used here.
javac -source 8 -target 8 -Xlint:-options -d "$work/classes" tests/fixtures/SignalThreadProbe.java \
    2>"$work/javac.log" || { cat "$work/javac.log" >&2; exit 1; }
jar cfe "$work/probe.jar" SignalThreadProbe -C "$work/classes" .
"$java" -XX:-UsePerfData -jar "$work/probe.jar" >"$work/expected"
if (($# == 0)); then set -- "$release"; fi
for target in "$@"; do
    "$cli" wasm --java-version "$target" "$work/probe.jar" -o "$work/probe.wasm"
    mv "$work/probe.jar" "$work/original.jar"
    "$cli" run "$work/probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    mv "$work/original.jar" "$work/probe.jar"
    echo "PASS SignalThreadProbe (target $target, reference Java $release)"
done
