#!/usr/bin/env bash
# With no arguments, run only the current release. Pass 8 11 17 21 25 for all targets.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- 25; fi
reference_release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
for release in "$@"; do
    probes=(XPathProbe XPathBindingsProbe XmlDatatypeProbe XmlDatatypeCalendarProbe XmlDatatypePrecisionProbe JgssProbe JgssTokenProbe)
    # XPathTypedProbe uses XPathFactory.setProperty, available since Java 18.
    if (( release >= 18 )); then probes+=(XPathTypedProbe); fi
    for probe in "${probes[@]}"; do
        classes="$work/$release/$probe"
        javac --release "$release" -d "$classes" "tests/fixtures/$probe.java"
        jar cfe "$work/app.jar" "$probe" -C "$classes" .
        "$java" -jar "$work/app.jar" >"$work/expected"
        "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/$probe.wasm"
        "$cli" run "$work/$probe.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        # Secure processing differs between the JDK 8–21 and JDK 25 profiles.
        if [[ $probe == XPathBindingsProbe && $release == "$reference_release" ]]; then
            "$java" -jar "$work/app.jar" secure >"$work/expected"
            "$cli" run "$work/$probe.wasm" -- secure >"$work/actual"
            diff -u "$work/expected" "$work/actual"
        fi
        echo "PASS $probe (Java $release)"
    done
done
