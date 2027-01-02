#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=ObjectStreamRelocationProbe
sed 's/^package current;/package former;/' "tests/fixtures/$probe.java" >"$work/$probe.java"
javac --release 8 -Xlint:-options -d "$work/classes" "$work/$probe.java" "tests/fixtures/$probe.java"
"$java" -cp "$work/classes" "former.$probe" write >"$work/data"
# The reader has no copy of the original class.
jar cfe "$work/app.jar" "current.$probe" -C "$work/classes" current
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
for mode in move wrong missing; do
    "$java" -jar "$work/app.jar" "$mode" <"$work/data" >"$work/expected"
    "$cli" run "$work/app.wasm" -- "$mode" <"$work/data" >"$work/out"
    diff -u "$work/expected" "$work/out"
    echo "PASS $probe ($mode, Java $version)"
done
