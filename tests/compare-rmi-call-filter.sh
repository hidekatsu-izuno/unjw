#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -Xlint:-options -d "$work/classes" tests/fixtures/RmiCallFilterProbe.java
jar cfe "$work/app.jar" RmiCallFilterProbe -C "$work/classes" .
timeout 30s java -Djava.rmi.server.hostname=127.0.0.1 -jar "$work/app.jar" > "$work/ref"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    if (( release < 11 )); then continue; fi
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS RMI call filters (Java $release)"
done
