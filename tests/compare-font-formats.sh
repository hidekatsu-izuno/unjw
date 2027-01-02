#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
font=${UNJW_DEJAVU_SANS:-/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf}
if [[ ! -r "$font" ]]; then
    echo "Set UNJW_DEJAVU_SANS to the path of DejaVuSans.ttf" >&2
    exit 1
fi
type1=${UNJW_TYPE1_FONT:-/usr/share/fonts/X11/Type1/C059-Roman.pfb}
if [[ ! -r "$type1" ]]; then
    echo "Set UNJW_TYPE1_FONT to the path of a Type 1 PFB font" >&2
    exit 1
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=FontFormatsProbe
javac -encoding UTF-8 --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
cp "$font" "$work/classes/face.ttf"
cp "$type1" "$work/classes/face.pfb"
jar cfe "$work/probe.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -XX:-UsePerfData -Djava.awt.headless=true -jar "$work/probe.jar" >"$work/expected"
    "$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
    "$cli" run "$work/probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $release)"
done
