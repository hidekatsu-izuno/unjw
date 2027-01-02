#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
java tests/fixtures/WriteBootstrapLinks.java "$work/classes"
javac --release 8 -Xlint:-options -cp "$work/classes" -d "$work/classes" tests/fixtures/BootstrapLinksProbe.java
jar cfe "$work/app.jar" BootstrapLinksProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm" || { cat "$work/ref"; exit 1; }
mv "$work/app.jar" "$work/saved.jar"
"$cli" run "$work/app.wasm" >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS BootstrapLinksProbe (Java $version, $(wc -c <"$work/app.wasm") bytes)"
