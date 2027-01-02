#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -Xlint:-options -d "$work/classes" tests/fixtures/Http2RetryProbe.java
jar cfe "$work/app.jar" Http2RetryProbe -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"

openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=127.0.0.1 \
    -addext subjectAltName=IP:127.0.0.1 -keyout "$work/key.pem" -out "$work/cert.pem" \
    2>"$work/openssl.log" || { cat "$work/openssl.log" >&2; exit 1; }
keytool -importcert -noprompt -alias loopback -file "$work/cert.pem" -keystore "$work/trust.jks" \
    -storetype JKS -storepass changeit
trust=("-Djavax.net.ssl.trustStore=$work/trust.jks" -Djavax.net.ssl.trustStoreType=JKS
       -Djavax.net.ssl.trustStorePassword=changeit)

for protocol in h2c tls; do
    peer=()
    if [[ $protocol == tls ]]; then peer=(--tls "$work/cert.pem" "$work/key.pem"); fi
    modes=(first-refused pooled-refused pooled-goaway)
    if [[ $version == 25 ]]; then
        modes+=(first-goaway first-post-refused pooled-post-refused pooled-post-goaway
                pooled-after-head pooled-refused-repeat pooled-refused-async first-refused-budget)
    fi
    for mode in "${modes[@]}"; do
        properties=()
        if [[ $mode == *-budget ]]; then properties=(-Djdk.httpclient.redirects.retrylimit=1); fi
        fixture=(python3 tests/fixtures/http2_retry.py "$mode" "${peer[@]}")
        "${fixture[@]}" "$java" "${trust[@]}" "${properties[@]}" -jar "$work/app.jar" >"$work/reference"
        SSL_CERT_FILE="$work/cert.pem" "${fixture[@]}" "$cli" run "${properties[@]}" "$work/app.wasm" -- >"$work/actual"
        if [[ $version != 25 ]]; then
            # Older profiles only exercise the send-count and exception-class gate.
            sed -i 's/^IOException:.*/IOException/' "$work/reference" "$work/actual"
        fi
        diff -u "$work/reference" "$work/actual"
    done
    echo "PASS Http2RetryProbe (Java $version, $protocol, ${#modes[@]} scenarios)"
done
