#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -Xlint:-options -d "$work/classes" tests/fixtures/HttpSubscriberInterruptProbe.java
jar cfe "$work/probe.jar" HttpSubscriberInterruptProbe -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { print $3 }')
    python3 tests/fixtures/http_inflight_cancel.py "$java" -jar "$work/probe.jar" >"$work/ref"
    if (( version < 21 )); then
        test "$(grep -cx 'connection=open' "$work/ref")" -eq 7
        test "$(grep -cx 'next=98 flag=false end=-1' "$work/ref")" -eq 7
    else
        test "$(grep -cx 'connection=closed' "$work/ref")" -eq 7
        test "$(grep -cx 'nested=java.io.IOException: subscription cancelled' "$work/ref")" -eq 6
    fi
    "$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
    python3 tests/fixtures/http_inflight_cancel.py "$cli" run "$work/probe.wasm" -- >"$work/out" || { cat "$work/out"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS HttpSubscriberInterruptProbe (Java $version)"
done
