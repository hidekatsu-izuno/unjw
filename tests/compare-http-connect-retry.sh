#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work" tests/fixtures/HttpConnectRetryProbe.java
jar cfe "$work/app.jar" HttpConnectRetryProbe -C "$work" HttpConnectRetryProbe.class
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
for scenario in unset true unset:1 true:1 false:1 :1 TrUe:1 yes:1; do
    value=${scenario%:*}
    options=()
    if [[ $value != unset ]]; then
        options+=("-Djdk.httpclient.disableRetryConnect=$value")
    fi
    if [[ $scenario == *:* ]]; then
        options+=("-Djdk.httpclient.redirects.retrylimit=${scenario#*:}")
    fi
    python3 tests/fixtures/http_connect_retry.py "$reference" "${options[@]}" -jar "$work/app.jar" >"$work/reference"
    python3 tests/fixtures/http_connect_retry.py "$cli" run "${options[@]}" "$work/app.wasm" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS HttpConnectRetryProbe (Java $version, scenario='$scenario')"
done
