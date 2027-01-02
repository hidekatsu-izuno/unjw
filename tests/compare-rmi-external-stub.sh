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
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/{RmiListServer,RmiStaticStubProbe,RmiExternalStubServer,RmiExternalStubProbe}.java
(
    cd "$work/classes"
    jar cfe "$work/missing.jar" RmiExternalStubProbe RmiExternalStubProbe.class 'RmiStaticStubProbe$Calc.class'
    jar cfe "$work/client.jar" RmiExternalStubProbe RmiExternalStubProbe.class 'RmiStaticStubProbe$Calc.class' 'RmiStaticStubProbe$Base_Stub.class'
)
# Compile a client with the same stub name and a different serialVersionUID.
sed '/class Base_Stub extends RemoteStub/a\        private static final long serialVersionUID = 99L;' \
    tests/fixtures/RmiStaticStubProbe.java > "$work/RmiStaticStubProbe.java"
javac --release 8 -Xlint:-options -d "$work/changed" "$work/RmiStaticStubProbe.java"
jar cfe "$work/incompatible.jar" RmiExternalStubProbe -C "$work/classes" RmiExternalStubProbe.class \
    -C "$work/classes" 'RmiStaticStubProbe$Calc.class' -C "$work/changed" 'RmiStaticStubProbe$Base_Stub.class'
java -Djava.rmi.server.hostname=127.0.0.1 -cp "$work/classes" RmiExternalStubServer > "$work/ports" &
server=$!
for ((i=0;i<100;i++)); do
    if [[ -s "$work/ports" ]]; then break; fi
    kill -0 "$server"
    sleep 0.1
done
read -r port < "$work/ports"
if (( $# == 0 )); then set -- 25; fi
for variant in client missing incompatible; do
    args=("$port")
    if [[ $variant != client ]]; then args+=("$variant"); fi
    timeout 30s java -jar "$work/$variant.jar" "${args[@]}" > "$work/ref"
    for release in "$@"; do
        target/debug/unjw wasm --java-version "$release" "$work/$variant.jar" -o "$work/app.wasm"
        target/debug/unjw run "$work/app.wasm" -- "${args[@]}" > "$work/out" || { cat "$work/out"; exit 1; }
        diff -u "$work/ref" "$work/out"
        echo "PASS external JRMP static stub $variant (Java $release)"
    done
done
