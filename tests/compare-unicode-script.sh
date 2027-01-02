#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work" tests/fixtures/UnicodeScriptProbe.java
jar cfe "$work/app.jar" UnicodeScriptProbe -C "$work" UnicodeScriptProbe.class
java -jar "$work/app.jar" > "$work/ref"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out"
    case "$release" in
        8) count=103 ;;
        11) count=142 ;;
        17) count=157 ;;
        21) count=164 ;;
        25) count=171 ;;
    esac
    # The shared cases use the JDK 25 oracle. Earlier enum sizes come from
    # ct.sym, and Todhri was added by Unicode 16 in the Java 25 target.
    if [[ $release == 25 ]]; then
        diff -u "$work/ref" "$work/out"
    else
        sed -e "s/^count=.*/count=$count/" -e 's/^new=.*/new=UNKNOWN/' "$work/ref" > "$work/expected"
        diff -u "$work/expected" "$work/out"
    fi
    echo "PASS Character.UnicodeScript (Java $release)"
done
