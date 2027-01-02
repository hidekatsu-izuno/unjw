#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/DefineInputProbe.java
jar cfe "$work/app.jar" DefineInputProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/reference"
[[ $(grep -cx '42' "$work/reference") == 4 ]]
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/removed.jar"
"$cli" run "$work/app.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS defineClass input validation and buffer positions (Java $version)"
