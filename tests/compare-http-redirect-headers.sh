#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
main=UrlRedirectHeadersProbe
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/UrlRedirectHeadersProbe.java
if (( version >= 11 )); then
    main=HttpRedirectHeadersProbe
    javac --release 11 -Xlint:-options -cp "$work/classes" -d "$work/classes" tests/fixtures/HttpRedirectHeadersProbe.java
fi
jar cfe "$work/app.jar" "$main" -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=127.0.0.1 \
    -addext subjectAltName=IP:127.0.0.1 -keyout "$work/key.pem" -out "$work/cert.pem" \
    2>"$work/openssl.log" || { cat "$work/openssl.log" >&2; exit 1; }
keytool -importcert -noprompt -alias loopback -file "$work/cert.pem" \
    -keystore "$work/trust.jks" -storetype JKS -storepass changeit

peer=(python3 tests/fixtures/http_redirect_headers.py "$work/cert.pem" "$work/key.pem")
for policy in default allow; do
    options=()
    if [[ $policy == allow ]]; then options+=("-Djdk.http.auth.tunneling.disabledSchemes="); fi
    "${peer[@]}" "$java" "${options[@]}" "-Djavax.net.ssl.trustStore=$work/trust.jks" -Djavax.net.ssl.trustStoreType=JKS -Djavax.net.ssl.trustStorePassword=changeit \
        -jar "$work/app.jar" "$policy" >"$work/ref"
    SSL_CERT_FILE="$work/cert.pem" "${peer[@]}" "$cli" run "${options[@]}" "$work/app.wasm" -- "$policy" >"$work/out" || { cat "$work/out" >&2; exit 1; }
    test "$(grep -cx 'protected 200' "$work/ref")" -eq 3
    grep -qx 'redirect defaults 200/302' "$work/ref"
    grep -qx 'read timeout 0' "$work/ref"
    grep -qx 'secure GET//X-Test' "$work/ref"
    if [[ $policy == allow ]]; then
        test "$(grep -cx 'protected tunnel GET//' "$work/ref")" -eq 2
        grep -qx 'protected tunnel POST/AB/' "$work/ref"
        test "$(grep -c '^auth PROXY .* true http tunnel basic 127.0.0.1$' "$work/ref")" -eq 1
    else
        test "$(grep -cx 'protected tunnel rejected' "$work/ref")" -eq 3
    fi
    diff -u "$work/ref" "$work/out"
    echo "PASS $main (Java $version, $policy)"
done
