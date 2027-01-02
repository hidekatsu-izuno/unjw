#!/usr/bin/env bash
# Use the post-11 JRT URI rules for every modular unjw profile.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- 11 17 21 25; fi
javac --release 11 -d "$work/classes" tests/fixtures/{JrtResourceProbe,JrtAttributesProbe}.java
for probe in JrtResourceProbe JrtAttributesProbe; do
    jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
    "$java" -jar "$work/app.jar" > "$work/expected"
    for version in "$@"; do
        "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run "$work/app.wasm" > "$work/actual" || { cat "$work/actual"; exit 1; }
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
    done
done
