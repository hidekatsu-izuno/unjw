#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/BundleScriptParentProbe.java
cp tests/fixtures/ValidationScriptProbe/*.properties "$work/classes/"
jar cfe "$work/app.jar" BundleScriptParentProbe -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -jar "$work/app.jar" fresh > "$work/expected"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" > "$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS BundleScriptParentProbe (Java $version)"
done
