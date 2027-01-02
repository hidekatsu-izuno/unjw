#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
probe=ImageSequenceProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
javac --release 8 -Xlint:-options -d "$work/generator" tests/fixtures/ImageSequenceFiles.java
java -Djava.awt.headless=true -cp "$work/generator" ImageSequenceFiles "$work/classes"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    formats=(GIF JPEG)
    if (( version >= 9 )); then formats+=(TIFF tagged.jpg); fi
    "$java" -Djava.awt.headless=true -jar "$work/app.jar" "${formats[@]}" >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" -- "${formats[@]}" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $version)"
done
