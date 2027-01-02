#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

main=HttpSocketBuffersProbe
javac --release 11 -d "$work/classes" tests/fixtures/HttpSocketBuffersProbe.java
if (( version >= 19 )); then
    main=HttpBoundSocketBuffersProbe
    javac --release 19 -cp "$work/classes" -d "$work/classes" "tests/fixtures/$main.java"
fi
jar cfe "$work/probe.jar" "$main" -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=127.0.0.1 \
    -addext subjectAltName=IP:127.0.0.1 -keyout "$work/key.pem" -out "$work/cert.pem" \
    2>"$work/openssl.log" || { cat "$work/openssl.log" >&2; exit 1; }
keytool -importcert -noprompt -alias loopback -file "$work/cert.pem" \
    -keystore "$work/trust.p12" -storetype PKCS12 -storepass changeit

peer=(python3 tests/fixtures/http_socket_buffers.py "$work/cert.pem" "$work/key.pem")
"${peer[@]}" "$java" "-Djavax.net.ssl.trustStore=$work/trust.p12" -Djavax.net.ssl.trustStorePassword=changeit \
    -jar "$work/probe.jar" >"$work/reference"
mv "$work/probe.jar" "$work/saved"
SSL_CERT_FILE="$work/cert.pem" "${peer[@]}" "$cli" run --no-aot-cache "$work/probe.wasm" -- >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS HTTP socket buffers (Java $version, direct, TLS and proxy)"
