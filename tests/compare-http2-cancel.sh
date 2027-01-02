#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
case ${1:-} in
    "") probe=Http2CancelProbe ;;
    --interrupt) probe=Http2InterruptProbe ;;
    --stream) probe=Http2StreamInterruptProbe ;;
    *) echo "Usage: $0 [--interrupt|--stream]" >&2; exit 2 ;;
esac
javac --release 11 -Xlint:-options -d "$work/classes" tests/fixtures/HttpInflightCancelProbe.java \
    tests/fixtures/Http2CancelProbe.java tests/fixtures/Http2InterruptProbe.java tests/fixtures/Http2StreamInterruptProbe.java
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
python3 tests/fixtures/http2_cancel.py "$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
python3 tests/fixtures/http2_cancel.py "$cli" run "$work/app.wasm" -- >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS $probe (Java $version)"

openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj "/CN=127.0.0.1" \
    -addext subjectAltName=IP:127.0.0.1 -keyout "$work/loopback.key" -out "$work/loopback.pem" \
    2>"$work/openssl.log" || { cat "$work/openssl.log" >&2; exit 1; }
keytool -importcert -noprompt -alias loopback -file "$work/loopback.pem" \
    -keystore "$work/loopback.jks" -storetype JKS -storepass changeit
tls=(python3 tests/fixtures/http2_cancel.py --tls "$work/loopback.pem" "$work/loopback.key")
"${tls[@]}" "$java" "-Djavax.net.ssl.trustStore=$work/loopback.jks" \
    -Djavax.net.ssl.trustStoreType=JKS -Djavax.net.ssl.trustStorePassword=changeit \
    -jar "$work/saved.jar" >"$work/ref-tls"
SSL_CERT_FILE="$work/loopback.pem" "${tls[@]}" "$cli" run "$work/app.wasm" -- >"$work/out-tls"
diff -u "$work/ref-tls" "$work/out-tls"
echo "PASS $probe TLS (Java $version)"
