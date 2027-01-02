#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -Xlint:-options -d "$work/classes" tests/fixtures/HttpHandlerFailureProbe.java
jar cfe "$work/app.jar" HttpHandlerFailureProbe -C "$work/classes" .
python3 tests/fixtures/cross_image_http.py "$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
python3 tests/fixtures/cross_image_http.py "$cli" run "$work/app.wasm" -- >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS HttpHandlerFailureProbe (Java $version)"

# Exercise both the buffered transport and an application handler on an untrusted server.
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj "/CN=127.0.0.1" \
    -addext subjectAltName=IP:127.0.0.1 -keyout "$work/loopback.key" -out "$work/loopback.pem" \
    2>"$work/openssl.log" || { cat "$work/openssl.log" >&2; exit 1; }
# Supply an unrelated trust anchor, including on JREs without a system cacerts file.
keytool -genkeypair -keyalg EC -dname "CN=unrelated" -alias unrelated -validity 1 \
    -keystore "$work/trust.jks" -storetype JKS -storepass changeit -keypass changeit \
    2>"$work/keytool.log" || { cat "$work/keytool.log" >&2; exit 1; }
tls=(python3 tests/fixtures/websocket_cookie.py --tls "$work/loopback.pem" "$work/loopback.key")
"${tls[@]}" "$java" "-Djavax.net.ssl.trustStore=$work/trust.jks" \
    -Djavax.net.ssl.trustStoreType=JKS -Djavax.net.ssl.trustStorePassword=changeit \
    -jar "$work/saved.jar" >"$work/ref-tls"
"${tls[@]}" "$cli" run "$work/app.wasm" -- >"$work/out-tls"
diff -u "$work/ref-tls" "$work/out-tls"
echo "PASS HttpHandlerFailureProbe TLS (Java $version)"
