#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
probe=AwtPaintProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/$probe.jar" "$probe" -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -Djava.awt.headless=true -jar "$work/$probe.jar" reference >"$work/expected"
    "$cli" compile --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
    "$cli" run --allow-dir "" "$work/$probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    for property in -Dawt.image.incrementaldraw=false -Dawt.image.redrawrate=17 -Dawt.image.redrawrate=-3; do
        "$java" -Djava.awt.headless=true "$property" -jar "$work/$probe.jar" notifications >"$work/expected"
        "$cli" run "$property" "$work/$probe.wasm" -- notifications >"$work/actual"
        diff -u "$work/expected" "$work/actual"
    done
    echo "PASS $probe (Java $version)"
done
