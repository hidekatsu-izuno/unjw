#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
font=${UNJW_DEJAVU_SANS:-/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf}
if [[ ! -r "$font" ]]; then
    echo "Set UNJW_DEJAVU_SANS to the path of DejaVuSans.ttf" >&2
    exit 1
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probes=(HeadlessSkiaProbe GraphicsImageProbe GraphicsPolygonProbe GraphicsCurvesProbe)
sources=()
for probe in "${probes[@]}"; do sources+=("tests/fixtures/$probe.java"); done
javac -encoding UTF-8 --release 8 -Xlint:-options -d "$work/classes" "${sources[@]}"
cp "$font" "$work/classes/DejaVuSans.ttf"
for probe in "${probes[@]}"; do
    files=("$probe.class")
    if [[ $probe == HeadlessSkiaProbe ]]; then files+=(DejaVuSans.ttf); fi
    (cd "$work/classes"; jar cfe "$work/$probe.jar" "$probe" "${files[@]}")
done
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
status=0
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    for probe in "${probes[@]}"; do
        "$java" -XX:-UsePerfData -Djava.awt.headless=true -jar "$work/$probe.jar" >"$work/expected"
        if "$cli" wasm --java-version "$release" "$work/$probe.jar" -o "$work/probe.wasm" &&
            "$cli" run "$work/probe.wasm" >"$work/actual" &&
            diff -u "$work/expected" "$work/actual"; then
            echo "PASS $probe (Java $release)"
        else
            echo "FAIL $probe (Java $release)" >&2
            status=1
        fi
    done
done
exit "$status"
