#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work" tests/fixtures/HttpTimeout{Phase,Route}Probe.java
jar cfe "$work/app.jar" HttpTimeoutRouteProbe -C "$work" HttpTimeoutRouteProbe.class -C "$work" HttpTimeoutPhaseProbe.class
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=127.0.0.1 \
    -addext subjectAltName=IP:127.0.0.1 -keyout "$work/key.pem" -out "$work/cert.pem" \
    2>"$work/openssl.log" || { cat "$work/openssl.log" >&2; exit 1; }
keytool -importcert -noprompt -alias loopback -file "$work/cert.pem" \
    -keystore "$work/test.jks" -storetype JKS -storepass changeit
runner=(node tests/fixtures/http_timeout_route.mjs "$work/cert.pem" "$work/key.pem")
"${runner[@]}" "$reference" "-Djavax.net.ssl.trustStore=$work/test.jks" \
    -Djavax.net.ssl.trustStoreType=JKS -Djavax.net.ssl.trustStorePassword=changeit -jar "$work/app.jar" >"$work/reference"
SSL_CERT_FILE="$work/cert.pem" "${runner[@]}" "$cli" run "$work/app.wasm" -- >"$work/actual"
diff -u "$work/reference" "$work/actual"
# Both timed out streams must be reset, with the same session still usable.
[[ $(grep -Fxc 'HTTP_2 1' "$work/actual") == 3 ]]
grep -Fxq 'cancelled 2 tunnels 2 2 1 1' "$work/actual"
grep -Fxq 'HTTP_2 2' "$work/actual"
grep -Fxq 'HTTP_2 3' "$work/actual"
echo "PASS HttpTimeoutRouteProbe (Java $version)"
