#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/RmiValueProbe.java
jar cfe "$work/app.jar" RmiValueProbe -C "$work/classes" .
for suppress in false true; do
    timeout 30s java -Djava.rmi.server.hostname=127.0.0.1 -jar "$work/app.jar" "$suppress" reference > "$work/ref-$suppress"
done
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw compile --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    for suppress in false true; do
        target/debug/unjw run "$work/app.wasm" -- "$suppress" > "$work/out"
        diff -u "$work/ref-$suppress" "$work/out"
        echo "PASS RMI value transfer (Java $release, suppressStackTraces=$suppress)"
    done
done
