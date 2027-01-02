#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -Xlint:-options -d "$work/classes" tests/fixtures/{SslEnginePair,SslConstraintsProbe,SslCertificateConstraintsProbe,HttpTlsConstraintsProbe}.java
openssl req -new -x509 -newkey rsa:2048 -nodes -days 2 -subj /CN=TestRoot \
    -addext basicConstraints=critical,CA:TRUE -out "$work/classes/ca.pem" -keyout "$work/ca.key" 2>"$work/openssl.log"
openssl req -new -newkey rsa:2048 -nodes -subj /CN=127.0.0.1 -keyout "$work/key.pem" \
    -out "$work/leaf.csr" 2>>"$work/openssl.log"
printf '%s\n' 'subjectAltName=IP:127.0.0.1,DNS:localhost' 'keyUsage=digitalSignature,keyEncipherment' >"$work/extensions"
openssl x509 -req -in "$work/leaf.csr" -CA "$work/classes/ca.pem" -CAkey "$work/ca.key" \
    -set_serial 2 -days 1 -sha256 -extfile "$work/extensions" -out "$work/cert.pem"
keytool -importcert -noprompt -alias loopback -file "$work/classes/ca.pem" \
    -keystore "$work/trust.p12" -storetype PKCS12 -storepass changeit
jar cfe "$work/probe.jar" HttpTlsConstraintsProbe -C "$work/classes" . -C "$work" cert.pem
peer=(python3 tests/fixtures/http_route_pool.py --tls "$work/cert.pem" "$work/key.pem" --dh src/wasm/archive_runtime/ffdhe/2048.pem --)
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { print $3 }')
    "$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
    "${peer[@]}" "$java" "-Djavax.net.ssl.trustStore=$work/trust.p12" -Djavax.net.ssl.trustStorePassword=changeit \
        -jar "$work/probe.jar" >"$work/reference"
    SSL_CERT_FILE="$work/classes/ca.pem" "${peer[@]}" "$cli" run "$work/probe.wasm" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS HttpTlsConstraintsProbe (Java $version)"
done
