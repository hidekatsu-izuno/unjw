#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/RmiStaticStubProbe.java
jar cfe "$work/app.jar" RmiStaticStubProbe -C "$work/classes" .
for ignore in false true; do
    timeout 30s java -Djava.rmi.server.hostname=127.0.0.1 -jar "$work/app.jar" "$ignore" > "$work/ref-$ignore"
done
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    for ignore in false true; do
        target/debug/unjw run "$work/app.wasm" -- "$ignore" > "$work/out"
        diff -u "$work/ref-$ignore" "$work/out"
        echo "PASS RMI generated stubs (Java $release, ignoreStubClasses=$ignore)"
    done
done
