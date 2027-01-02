#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work/classes" tests/fixtures/HttpNoContentProbe.java
jar cfe "$work/app.jar" HttpNoContentProbe -C "$work/classes" .
python3 tests/fixtures/http_interim.py "$java" -jar "$work/app.jar" >"$work/ref"
test "$(grep -c ' 204 0$' "$work/ref")" -eq 4
test "$(grep -c ' java.io.IOException unexpected content length header with 204 response$' "$work/ref")" -eq 4
test "$(grep -Ec ' (200|304) (HEAD|head|HeAd|GET) (17|chunked) 0$' "$work/ref")" -eq 16
test "$(grep -Ec ' (absent|zero) reuse true$' "$work/ref")" -eq 4
test "$(grep -Ec ' (nonzero|chunked) reuse false$' "$work/ref")" -eq 4
test "$(grep -c ' stream -1$' "$work/ref")" -eq 16
grep -qx 'handlers=20' "$work/ref"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
python3 tests/fixtures/http_interim.py "$cli" run "$work/app.wasm" -- >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS HttpNoContentProbe (Java $version)"
