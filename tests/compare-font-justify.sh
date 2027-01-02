#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
font=${UNJW_JUSTIFY_FONT:-/usr/share/fonts/truetype/fonts-japanese-gothic.ttf}
if [[ ! -r "$font" ]]; then font=${UNJW_DEJAVU_SANS:-/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf}; fi
if [[ ! -r "$font" ]]; then
    echo "Set UNJW_JUSTIFY_FONT to the path of a TrueType font" >&2
    exit 1
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=FontJustifyProbe
javac -encoding UTF-8 --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
cp "$font" "$work/classes/test.ttf"
jar cfe "$work/probe.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -Djava.awt.headless=true -jar "$work/probe.jar" >"$work/expected"
    "$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
    "$cli" run "$work/probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $release)"
done
