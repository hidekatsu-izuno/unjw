#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 21 -d "$work/classes" tests/fixtures/HttpClientLifecycleProbe.java
jar cfe "$work/app.jar" HttpClientLifecycleProbe -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    python3 tests/fixtures/http_client_lifecycle.py "$java" -jar "$work/app.jar" >"$work/ref"
    python3 tests/fixtures/http_client_lifecycle.py "$cli" run --allow-outgoing 127.0.0.1 "$work/app.wasm" -- >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS HttpClientLifecycleProbe (Java $version)"
done
