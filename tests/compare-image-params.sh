#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for probe in ImageParamsProbe ImageWriteParamOverrideProbe ImageBandBoundsProbe ImagePluginParamProbe; do
    javac --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    "$java" -Djava.awt.headless=true -jar "$work/app.jar" >"$work/ref"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/$probe.wasm"
    mv "$work/app.jar" "$work/$probe.jar"
    "$cli" run "$work/$probe.wasm" >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS $probe (Java $version)"
done
javac --release 8 -Xlint:-options -d "$work/writer" tests/fixtures/ImageWriterRegionProbe.java
jar cfe "$work/region.jar" ImageWriterRegionProbe -C "$work/writer" .
formats=(PNG BMP)
if (( version >= 9 )); then formats+=(TIFF); fi
"$java" -Djava.awt.headless=true -jar "$work/region.jar" "${formats[@]}" >"$work/ref"
"$cli" wasm --java-version "$version" "$work/region.jar" -o "$work/region.wasm"
mv "$work/region.jar" "$work/writer-saved.jar"
"$cli" run "$work/region.wasm" -- "${formats[@]}" >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS ImageWriterRegionProbe (Java $version)"
