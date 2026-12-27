#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
cleanup() {
    if [[ -n ${server:-} ]]; then
        kill "$server" 2>/dev/null || true
        wait "$server" 2>/dev/null || true
    fi
    rm -rf "$work"
}
trap cleanup EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/{RmiListServer,SslRmiHandshakeProbe,RmiTlsRegistryServer,RmiTlsRegistryProbe}.java
bash tests/rmi-test-keys.sh "$work"
(cd "$work/classes" && jar cfe "$work/app.jar" RmiTlsRegistryProbe RmiTlsRegistryProbe*.class SslRmiHandshakeProbe.class client.p12 trust.p12)
java -Djava.rmi.server.hostname=127.0.0.1 -cp "$work/classes" RmiTlsRegistryServer > "$work/ports" &
server=$!
for ((i=0;i<100;i++)); do
    if [[ -s "$work/ports" ]]; then break; fi
    kill -0 "$server"
    sleep 0.1
done
read -r port directory < "$work/ports"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    for protocol in TLSv1.2 TLSv1.3; do
        timeout 30s java -jar "$work/app.jar" "$port" "$protocol" "$directory" > "$work/ref"
        target/debug/unjw run --allow-outgoing 127.0.0.1 --allow-dir "" "$work/app.wasm" -- "$port" "$protocol" "$directory" > "$work/out" || { cat "$work/out"; exit 1; }
        diff -u "$work/ref" "$work/out"
        echo "PASS mutual TLS JRMP registry ($protocol, Java $release)"
    done
done
