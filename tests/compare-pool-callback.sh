#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/PoolCallbackProbe.java
jar cfe "$work/app.jar" PoolCallbackProbe -C "$work/classes" .
java -jar "$work/app.jar" >"$work/expected"
for version in 8 11 17 21 25; do
    "$cli" run --allow-dir "" --allow-outgoing "" --java-version "$version" "$work/app.jar" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS executor callback (Java $version)"
done
