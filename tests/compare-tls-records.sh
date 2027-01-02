#!/usr/bin/env bash
# Compare TLS records, engine negotiation or loopback socket interoperability.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
socket_options=()
probe=SslCipherOrderProbe
sources=("tests/fixtures/SslEnginePair.java" "tests/fixtures/$probe.java")
release=11
if [[ ${1:-} == --available ]]; then
    probe=SslSocketAvailableProbe
    sources=("tests/fixtures/SslEnginePair.java" "tests/fixtures/$probe.java")
    socket_options=(--available)
    release=8
    shift
elif [[ ${1:-} == --creation || ${1:-} == --vectors || ${1:-} == --constraints ]]; then
    probe=SslSessionCreationProbe
    if [[ $1 == --vectors ]]; then probe=SslEngineVectorProbe; fi
    if [[ $1 == --constraints ]]; then probe=SslConstraintsProbe; fi
    shift
    sources=("tests/fixtures/SslEnginePair.java" "tests/fixtures/$probe.java")
    release=8
elif [[ ${1:-} == --negotiation || ${1:-} == --sockets || ${1:-} == --certificate-signatures ]]; then
    probe=SslNegotiationProbe
    if [[ $1 == --certificate-signatures ]]; then
        probe=SslSocketNegotiationProbe
        socket_options=(--certificate-signatures)
    elif [[ $1 == --sockets ]]; then
        probe=SslSocketNegotiationProbe
    fi
    shift
    sources+=("tests/fixtures/SslConstraintsProbe.java" "tests/fixtures/$probe.java")
    release=21
fi
javac --release "$release" -Xlint:-options -d "$work/classes" "${sources[@]}"
if [[ ${socket_options[0]:-} == --certificate-signatures ]]; then
    keytool -genkeypair -alias server -keyalg RSA -keysize 2048 -sigalg SHA384withRSA -dname CN=localhost \
        -storetype PKCS12 -storepass unjw-fixture -keystore "$work/classes/cipher-order.p12" \
        -validity 3 -noprompt
elif [[ $probe == SslSocketNegotiationProbe && ${UNJW_TLS_CERTIFICATE:-pss} == pss ]]; then
    # Match the peer’s signature_algorithms_cert list.
    openssl req -x509 -newkey rsa:2048 -nodes -days 3 -subj /CN=localhost -sha256 \
        -sigopt rsa_padding_mode:pss -sigopt rsa_pss_saltlen:digest \
        -keyout "$work/key.pem" -out "$work/cert.pem" 2>"$work/keygen.log"
    openssl pkcs12 -export -name server -inkey "$work/key.pem" -in "$work/cert.pem" \
        -passout pass:unjw-fixture -out "$work/classes/cipher-order.p12"
else
    keytool -genkeypair -alias server -keyalg RSA -keysize 2048 -dname CN=localhost \
        -storetype PKCS12 -storepass unjw-fixture -keystore "$work/classes/cipher-order.p12" \
        -validity 3 -noprompt
fi
if [[ $probe == SslNegotiationProbe ]]; then
    java -cp "$work/classes" "$probe" generate >"$work/classes/hello.bin"
fi
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { print $3 }')
    release=${release#1.}
    "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    if [[ $probe == SslSocketNegotiationProbe || $probe == SslSocketAvailableProbe ]]; then
        python3 tests/tls-socket-negotiation.py "$java" "$cli" "$work" "${socket_options[@]}"
        continue
    fi
    "$java" -jar "$work/app.jar" >"$work/expected"
    "$cli" run "$work/app.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $release)"
done
