#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -d "$work/classes" tests/fixtures/HiddenInitializationProbe.java
jar cfe "$work/app.jar" HiddenInitializationProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/reference"
[[ $(grep -c '^java.lang.NoClassDefFoundError Could not initialize class <hidden>$' "$work/reference") == 4 ]]
[[ $(grep -cx true "$work/reference") == 7 ]]
[[ $(tail -1 "$work/reference") == 2 ]]
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/removed.jar"
"$cli" run "$work/app.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS hidden class initialization (Java $version)"
