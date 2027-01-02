#!/usr/bin/env bash
# Compare Image I/O streams, events, providers, metadata and headless accessibility.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [[ ${1:-} == --partial-write ]]; then
    shift
    if (( $# == 0 )); then set -- "$java"; fi
    probe=ImagePartialWriteProbe
    javac --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    for java in "$@"; do
        version=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
        "$java" -Djava.awt.headless=true -jar "$work/app.jar" >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run "$work/app.wasm" -- bulk-tiff >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
    done
    exit 0
fi
for probe in AccessibilityProbe ImageStreamProbe ImageFileProbe ImageSpiProbe ImageEventProbe ImageStreamCodecProbe ImageCustomStreamProbe ImageMetadataNodeProbe ImageMetadataProbe ImageMetadataFormatProbe; do
    javac --release 25 -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    reference_args=()
    run_args=()
    if [[ $probe == ImageFileProbe ]]; then
        mkdir "$work/files"
        reference_args=("$work/files")
        run_args=(--allow-dir "$work/files::.")
    fi
    "$java" -jar "$work/app.jar" "${reference_args[@]}" >"$work/expected"
    "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/$probe.wasm"
    "$cli" run "${run_args[@]}" "$work/$probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java 25)"
done
