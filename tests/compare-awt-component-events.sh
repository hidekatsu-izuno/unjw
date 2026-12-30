#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=AwtComponentEventsProbe
if [[ ${1:-} == --initialization ]]; then
    shift
    probe=ComponentInitializationProbe
fi
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/$probe.jar" "$probe" -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -Djava.awt.headless=true -jar "$work/$probe.jar" >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
    "$cli" run --allow-dir "" "$work/$probe.wasm" >"$work/actual"
    if [[ $probe == ComponentInitializationProbe ]]; then
        "$java" -Djava.awt.headless=true -jar "$work/$probe.jar" invalid >>"$work/expected"
        "$cli" run --allow-dir "" "$work/$probe.wasm" -- invalid >>"$work/actual"
    fi
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $version)"
done
