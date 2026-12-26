#!/usr/bin/env bash
# Self-contained chain. SSL_CERT_FILE is the test process's default root set.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/CertificateLimitsProbe.java
openssl req -new -x509 -newkey rsa:2048 -nodes -days 3 -subj /CN=Root \
    -addext basicConstraints=critical,CA:TRUE -out "$work/classes/root.pem" -keyout "$work/root.key" 2>"$work/keygen.log"
openssl req -new -newkey rsa:2048 -nodes -subj /CN=localhost -out "$work/leaf.csr" -keyout "$work/leaf.key" 2>>"$work/keygen.log"
echo 'keyUsage=critical,digitalSignature,keyEncipherment' >"$work/extensions"
openssl x509 -req -in "$work/leaf.csr" -CA "$work/classes/root.pem" -CAkey "$work/root.key" \
    -set_serial 2 -days 1 -sha256 -extfile "$work/extensions" -out "$work/classes/leaf.pem"
keytool -importcert -noprompt -alias root -file "$work/classes/root.pem" \
    -keystore "$work/trust.p12" -storetype PKCS12 -storepass changeit
jar cfe "$work/app.jar" CertificateLimitsProbe -C "$work/classes" .
if (($# == 0)); then set -- java; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { print $3 }')
    release=${release#1.}
    ref=("$java" "-Djavax.net.ssl.trustStore=$work/trust.p12" -Djavax.net.ssl.trustStorePassword=changeit)
    if [[ ${REFERENCE_ONLY:-} != 1 ]]; then
        "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    fi
    for rule in 'RSA keySize < 3072' 'RSA keySize < 2048' 'SHA256' 'SHA384' 'SHA256withRSA' \
        'SHA-256 denyAfter 2000-01-01' 'SHA256 denyAfter 2100-01-01' 'SHA256 usage TLSServer' \
        'SHA256 usage TLSClient' 'SHA256 jdkCA & usage TLSServer'; do
        echo "jdk.certpath.disabledAlgorithms=$rule" >"$work/limits"
        "${ref[@]}" "-Djava.security.properties=$work/limits" -jar "$work/app.jar" >"$work/reference"
        if [[ ${REFERENCE_ONLY:-} == 1 ]]; then
            echo "$release $rule $(paste -sd, "$work/reference")"
            continue
        fi
        if [[ $rule == *jdkCA* ]]; then
            # The test JVM uses an explicit trustStore. Only the guest's
            # default manager sees the same root via the OS default store.
            sed -i '$s/^trusted$/rejected/' "$work/reference"
        fi
        SSL_CERT_FILE="$work/classes/root.pem" "$cli" run --allow-dir "$work::/config" \
            -Djava.security.properties=/config/limits "$work/app.wasm" >"$work/actual"
        diff -u "$work/reference" "$work/actual" || { echo "failed: $rule" >&2; exit 1; }
    done
    if [[ ${REFERENCE_ONLY:-} == 1 ]]; then continue; fi
    for rule in SHA384 SHA256; do "${ref[@]}" -jar "$work/app.jar" "$rule"; done >"$work/reference"
    SSL_CERT_FILE="$work/classes/root.pem" "$cli" run "$work/app.wasm" -- SHA384 SHA256 >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS certificate restrictions (Java $release)"
done
