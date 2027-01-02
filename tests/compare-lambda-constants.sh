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
java tests/fixtures/WriteLambdaConstants.java "$work/classes"
javac --release 11 -Xlint:-options -cp "$work/classes" -d "$work/classes" tests/fixtures/LambdaConstantsProbe.java
jar cfe "$work/app.jar" LambdaConstantsProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm" || { cat "$work/ref"; exit 1; }
mv "$work/app.jar" "$work/saved.jar"
"$cli" run "$work/app.wasm" >"$work/out" || { cat "$work/out"; exit 1; }
diff -u "$work/ref" "$work/out"
echo "PASS LambdaConstantsProbe (Java $version, $(wc -c <"$work/app.wasm") bytes)"
