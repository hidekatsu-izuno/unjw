#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

javac --release 11 -d "$work/classes" tests/fixtures/Http2ReceiveSettingsProbe.java
jar cfe "$work/probe.jar" Http2ReceiveSettingsProbe -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=127.0.0.1 \
    -addext subjectAltName=IP:127.0.0.1 -keyout "$work/key.pem" -out "$work/cert.pem" \
    2>"$work/openssl.log" || { cat "$work/openssl.log" >&2; exit 1; }
keytool -importcert -noprompt -alias loopback -file "$work/cert.pem" \
    -keystore "$work/trust.p12" -storetype PKCS12 -storepass changeit

peer=(python3 tests/fixtures/http2_receive_settings.py)
trust=("-Djavax.net.ssl.trustStore=$work/trust.p12" -Djavax.net.ssl.trustStorePassword=changeit)
for profile in default override invalid handler disabled; do
    properties=()
    args=()
    mode=async
    case $profile in
        override) properties=(-Djdk.httpclient.windowsize=0x9000
                              -Djdk.httpclient.connectionWindowSize=0x40000
                              -Djdk.httpclient.maxframesize=32768
                              -Djdk.httpclient.hpack.maxheadertablesize=0x2000
                              -Djdk.httpclient.enablepush=1
                              -Djdk.httpclient.maxstreams=7) ;;
        invalid) properties=(-Djdk.httpclient.windowsize=16383
                             -Djdk.httpclient.connectionWindowSize=100000
                             -Djdk.httpclient.maxframesize=16777216
                             -Djdk.httpclient.hpack.maxheadertablesize=-1
                             -Djdk.httpclient.enablepush=2
                             -Djdk.httpclient.maxstreams=-1) ;;
        handler) mode=push
                 args=(push) ;;
        disabled) mode=push
                  args=(push)
                  properties=(-Djdk.httpclient.hpack.maxheadertablesize=0
                              -Djdk.httpclient.enablepush=0
                              -Djdk.httpclient.maxstreams=0) ;;
    esac
    "${peer[@]}" "$java" "${properties[@]}" -jar "$work/probe.jar" "${args[@]}" >"$work/reference"
    "${peer[@]}" "$cli" run --no-aot-cache "${properties[@]}" "$work/probe.wasm" -- "${args[@]}" >"$work/actual"
    diff -u "$work/reference" "$work/actual"

    tls=("${peer[@]}" --tls "$work/cert.pem" "$work/key.pem")
    "${tls[@]}" "$java" "${trust[@]}" "${properties[@]}" -jar "$work/probe.jar" "$mode" >"$work/reference"
    SSL_CERT_FILE="$work/cert.pem" "${tls[@]}" "$cli" run --no-aot-cache \
        "${properties[@]}" "$work/probe.wasm" -- "$mode" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
done
echo "PASS HTTP/2 receive settings (Java $version, h2c and TLS)"
