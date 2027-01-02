#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
mkdir -p "$work/classes/xml"
printf '<root>archive</root>' > "$work/classes/xml/sample.xml"
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/DomUriProbe.java
jar cfe "$work/app.jar" DomUriProbe -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    python3 tests/fixtures/dom_uri.py "$java" -jar "$work/app.jar" > "$work/ref"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/saved.jar"
    python3 tests/fixtures/dom_uri.py "$cli" run "$work/app.wasm" -- > "$work/out"
    mv "$work/saved.jar" "$work/app.jar"
    diff -u "$work/ref" "$work/out"
    echo "PASS DomUriProbe (Java $version)"
done
