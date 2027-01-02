#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=ExternalizableProbe
release=8
if [[ ${1:-} == --kinds ]]; then
    probe=ExternalizableKindsProbe
    release=17
fi
javac --release "$release" -encoding UTF-8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
for protocol in 1 2; do
    "$java" -jar "$work/saved.jar" write "$protocol" >"$work/java.ser"
    "$java" -jar "$work/saved.jar" read "$protocol" <"$work/java.ser" >"$work/expected"
    "$cli" run "$work/app.wasm" -- read "$protocol" <"$work/java.ser" >"$work/read"
    diff -u "$work/expected" "$work/read"
    "$cli" run "$work/app.wasm" -- write "$protocol" >"$work/wasm.ser"
    cmp "$work/java.ser" "$work/wasm.ser"
    "$java" -jar "$work/saved.jar" read "$protocol" <"$work/wasm.ser" >"$work/roundtrip"
    diff -u "$work/expected" "$work/roundtrip"
    if [[ $probe == ExternalizableProbe ]]; then
        "$java" -jar "$work/saved.jar" broken "$protocol" >"$work/broken.ser"
        "$java" -jar "$work/saved.jar" read "$protocol" <"$work/broken.ser" >"$work/expected"
        "$cli" run "$work/app.wasm" -- read "$protocol" <"$work/broken.ser" >"$work/read"
        diff -u "$work/expected" "$work/read"
    fi
    echo "PASS $probe (Java $version, protocol $protocol)"
done
