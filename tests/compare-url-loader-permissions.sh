#!/usr/bin/env bash
# Run against a pre-24 JDK and a newer JDK to exercise both permission models.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/UrlLoaderPermissionsProbe.java
jar cfe "$work/app.jar" UrlLoaderPermissionsProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/expected"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
"$cli" run "$work/app.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS UrlLoaderPermissionsProbe (Java $version)"
