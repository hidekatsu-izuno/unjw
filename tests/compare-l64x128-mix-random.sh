#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
if ((release < 17)); then
    echo "SKIP L64 and L128 generators require Java 17 or later"
    exit 0
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -d "$work/classes" tests/fixtures/L64X128MixRandomProbe.java
jar cfe "$work/probe.jar" L64X128MixRandomProbe -C "$work/classes" .
"$java" -jar "$work/probe.jar" >"$work/expected"
"$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
mv "$work/probe.jar" "$work/original.jar"
"$cli" run "$work/probe.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS L64 and L128 random generators (Java $release)"
