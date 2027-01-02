#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work" tests/fixtures/UnicodeBlockProbe.java
jar cfe "$work/app.jar" UnicodeBlockProbe -C "$work" UnicodeBlockProbe.class
java -jar "$work/app.jar" > "$work/ref"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out"
    if [[ $release == 25 ]]; then
        diff -u "$work/ref" "$work/out"
    else
        # Todhri (Unicode 16) is absent in Java 8 through 21.
        sed -e 's/^new=TODHRI$/new=null/' -e 's/^alias=TODHRI$/alias=unavailable/' "$work/ref" > "$work/expected"
        diff -u "$work/expected" "$work/out"
    fi
    echo "PASS Character.UnicodeBlock (Java $release)"
done
