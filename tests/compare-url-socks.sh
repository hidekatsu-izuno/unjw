#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
main=UrlSocksProbe
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/UrlSocksProbe.java
jar cfe "$work/app.jar" "$main" -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=127.0.0.1 \
    -addext subjectAltName=IP:127.0.0.1 -keyout "$work/key.pem" -out "$work/cert.pem" \
    2>"$work/openssl.log" || { cat "$work/openssl.log" >&2; exit 1; }
keytool -importcert -noprompt -alias loopback -file "$work/cert.pem" \
    -keystore "$work/trust.jks" -storetype JKS -storepass changeit

for method in 4 0 2; do
    peer=(python3 tests/fixtures/url_socks.py "$method" "$work/cert.pem" "$work/key.pem")
    "${peer[@]}" "$java" -Duser.name=guest "-Djavax.net.ssl.trustStore=$work/trust.jks" -Djavax.net.ssl.trustStoreType=JKS -Djavax.net.ssl.trustStorePassword=changeit \
        -jar "$work/app.jar" >"$work/ref" || { cat "$work/ref"; exit 1; }
    SSL_CERT_FILE="$work/cert.pem" "${peer[@]}" "$cli" run -Duser.name=guest "$work/app.wasm" -- >"$work/out" || { cat "$work/ref" "$work/out"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS $main (Java $version, SOCKS scenario $method)"
done
