#!/usr/bin/env bash
# Optional exhaustive small-oval check. Compares 739,600 alpha values.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=GraphicsOvalSweep
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/probe.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -XX:-UsePerfData -Djava.awt.headless=true -jar "$work/probe.jar" reference >"$work/expected"
    test "$(wc -c <"$work/expected")" -eq 739600
    "$cli" compile --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
    "$cli" run "$work/probe.wasm" >"$work/actual"
    cmp "$work/expected" "$work/actual"
    echo "PASS $probe (Java $release, 1600 ovals)"
done
