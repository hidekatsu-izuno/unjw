#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { print $3 }')
if (( version < 21 )); then echo "HTTP/2 idle timeout requires Java 21+" >&2; exit 1; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

javac --release 11 -d "$work/classes" tests/fixtures/Http2IdleProbe.java
jar cfe "$work/probe.jar" Http2IdleProbe -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=127.0.0.1 \
    -addext subjectAltName=IP:127.0.0.1 -keyout "$work/key.pem" -out "$work/cert.pem" \
    2>"$work/openssl.log" || { cat "$work/openssl.log" >&2; exit 1; }
keytool -importcert -noprompt -alias loopback -file "$work/cert.pem" \
    -keystore "$work/trust.p12" -storetype PKCS12 -storepass changeit

peer=(python3 tests/fixtures/http2_idle.py)
trust=("-Djavax.net.ssl.trustStore=$work/trust.p12" -Djavax.net.ssl.trustStorePassword=changeit)
for protocol in h2c tls; do
    endpoint=("${peer[@]}")
    jvm=()
    if [[ $protocol == tls ]]; then
        endpoint+=(--tls "$work/cert.pem" "$work/key.pem")
        jvm=("${trust[@]}")
    fi
    for profile in override fallback longer; do
        case $profile in
            override) properties=(-Djdk.httpclient.keepalive.timeout=30 -Djdk.httpclient.keepalive.timeout.h2=1) ;;
            fallback) properties=(-Djdk.httpclient.keepalive.timeout=1 -Djdk.httpclient.keepalive.timeout.h2=-1) ;;
            longer) properties=(-Djdk.httpclient.keepalive.timeout=1 -Djdk.httpclient.keepalive.timeout.h2=30) ;;
        esac
        "${endpoint[@]}" "$java" "${jvm[@]}" "${properties[@]}" -jar "$work/probe.jar" >"$work/reference"
        SSL_CERT_FILE="$work/cert.pem" "${endpoint[@]}" "$cli" run "${properties[@]}" "$work/probe.wasm" -- >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        echo "PASS HTTP/2 idle timeout (Java $version, $protocol, $profile)"
    done
done
