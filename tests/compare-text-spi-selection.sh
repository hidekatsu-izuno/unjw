#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mode=${1:-}
measure=false
if [[ $mode == --measure-defined ]]; then mode=--defined; measure=true; fi
orders=(SPI,CLDR CLDR,SPI default SPI)
if [[ $mode == --order ]]; then
    orders=("${2:?missing locale provider order}")
    shift 2
fi
if [[ $mode == --state || $mode == --defined ]]; then shift; fi
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
# Reuse native code across independent JVM settings and initialization orders.
# Keep the private cache outside the guest's file system.
cache=()
if [[ $(uname -s) == Linux ]]; then cache=(--aot-cache-dir "$work/cache"); fi
run=("$cli" run --allow-dir "" "${cache[@]}")
classes=$work/classes
mkdir -p "$classes/META-INF/services"
if [[ $mode == --state || $mode == --defined ]]; then
    echo 'TextSpiStateProbe$Numbers' > "$classes/META-INF/services/java.text.spi.NumberFormatProvider"
    probe=TextSpiStateProbe
    cases=(main)
    if [[ $mode == --defined ]]; then
        probe=DefinedTextSpiProbe
        if $measure; then cases=(measure); else cases+=(defined); fi
        javac --release 11 -d "$classes" tests/fixtures/{TextSpiStateProbe,DefinedTextSpiProbe}.java
        mv "$classes/DefinedTextSpiProbe\$Reader.class" "$classes/Reader.bin"
    else
        javac --release 11 -d "$classes" tests/fixtures/TextSpiStateProbe.java
    fi
    jar cfe "$work/spi.jar" "$probe" -C "$classes" .
    for java in "$@"; do
        version=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { print $3 }')
        "$cli" compile --java-version "$version" "$work/spi.jar" -o "$work/app.wasm"
        for first in "${cases[@]}"; do
            args=()
            if [[ $first == defined ]]; then args+=(first); fi
            if [[ $first == measure ]]; then
                args+=(measure)
                echo "OpenJDK $version" >&2
                wc -c "$work/app.wasm" >&2
                LC_ALL=C grep -aoE 'unjw[.]provider/[a-f0-9]{64}/[0-9]+/[01]/[a-zA-Z/]+[.][a-zA-Z]+' "$work/app.wasm" >&2 || true
            fi
            "$java" -jar "$work/spi.jar" "${args[@]}" >"$work/expected"
            if $measure; then echo "unjw" >&2; fi
            "${run[@]}" "$work/app.wasm" -- "${args[@]}" >"$work/actual"
            diff -u "$work/expected" "$work/actual"
            if $measure; then
                echo "PASS $probe (Java $version, timings)"
            else
                echo "PASS $probe (Java $version, $first first)"
            fi
        done
    done
    exit 0
fi
printf '%s\n' 'TextSpiProbe$Numbers' 'TextSpiSelectionProbe$ParentNumbers' > "$classes/META-INF/services/java.text.spi.NumberFormatProvider"
for entry in BreakIterator:Breaks Collator:Order DateFormat:Dates DateFormatSymbols:Months DecimalFormatSymbols:Decimals; do
    echo "TextSpiSelectionProbe\$${entry#*:}" > "$classes/META-INF/services/java.text.spi.${entry%:*}Provider"
done
javac --release 8 -Xlint:-options -d "$classes" tests/fixtures/TextSpi{,Selection}Probe.java
jar cfe "$work/spi.jar" TextSpiSelectionProbe -C "$classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" compile --java-version "$version" "$work/spi.jar" -o "$work/app.wasm"
    for order in "${orders[@]}"; do
        "$java" -jar "$work/spi.jar" "$order" >"$work/expected"
        "${run[@]}" "$work/app.wasm" -- "$order" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS TextSpiSelectionProbe (Java $version, $order)"
    done
done
