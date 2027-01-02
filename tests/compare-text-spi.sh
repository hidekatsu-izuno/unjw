#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
classes=$work/classes
mkdir -p "$classes/META-INF/services"
echo 'TextSpiProbe$Numbers' > "$classes/META-INF/services/java.text.spi.NumberFormatProvider"
javac --release 8 -Xlint:-options -d "$classes" tests/fixtures/TextSpiProbe.java
jar cfe "$work/TextSpiProbe.jar" TextSpiProbe -C "$classes" .
javac --release 17 -cp "$classes" -d "$classes" tests/fixtures/TextSpiCompactProbe.java
jar cfe "$work/TextSpiCompactProbe.jar" TextSpiCompactProbe -C "$classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    for probe in TextSpiProbe TextSpiCompactProbe; do
        if (( version < 17 )) && [[ $probe == TextSpiCompactProbe ]]; then continue; fi
        "$java" -jar "$work/$probe.jar" >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
        "$cli" run "$work/$probe.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
    done
done
