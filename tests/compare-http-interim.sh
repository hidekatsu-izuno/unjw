#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work" tests/fixtures/Http{Interim,Upgrade}Probe.java
jar cfe "$work/upgrade.jar" HttpUpgradeProbe -C "$work" HttpUpgradeProbe.class
"$cli" wasm --java-version "$version" "$work/upgrade.jar" -o "$work/upgrade.wasm"
python3 tests/fixtures/http_interim.py "$java" -jar "$work/upgrade.jar" >"$work/ref"
python3 tests/fixtures/http_interim.py "$cli" run "$work/upgrade.wasm" -- >"$work/out"
diff -u "$work/ref" "$work/out"
test "$(grep -cx 'new true' "$work/ref")" -eq 4
test "$(grep -cx 'reuse true' "$work/ref")" -eq 4
test "$(grep -c '^early-.*h2 java.io.IOException Unable to handle 101 while waiting for 100$' "$work/ref")" -eq 4
test "$(grep -cx 'continue-h2 200 HTTP_2 sent' "$work/ref")" -eq 2
echo "PASS HttpUpgradeProbe (Java $version)"
jar cfe "$work/app.jar" HttpInterimProbe -C "$work" HttpInterimProbe.class
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
for limit in 2 0; do
    option="-Djdk.httpclient.maxNonFinalResponses=$limit"
    python3 tests/fixtures/http_interim.py "$java" "$option" -jar "$work/app.jar" >"$work/ref"
    python3 tests/fixtures/http_interim.py "$cli" run "$option" "$work/app.wasm" -- >"$work/out"
    diff -u "$work/ref" "$work/out"
    test "$(grep -c 'java.net.ProtocolException Unexpected 101 response, when not upgrading' "$work/ref")" -eq 8
    if [[ $version == 25 ]]; then
        handlers=16
        if [[ $limit == 2 ]]; then handlers=14; fi
        grep -qx "handlers=$handlers" "$work/ref"
    fi
    echo "PASS HttpInterimProbe (Java $version, limit=$limit)"
done
