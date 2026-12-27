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
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/{RmiListServer,RmiStaticStubProbe,RmiFactoryServiceServer,RmiFactoryServiceProbe}.java
(cd "$work/classes" && jar cfe "$work/app.jar" RmiFactoryServiceProbe RmiFactoryServiceProbe*.class 'RmiStaticStubProbe$Calc.class' 'RmiStaticStubProbe$Base_Stub.class')
java -Djava.rmi.server.hostname=127.0.0.1 -cp "$work/classes" RmiFactoryServiceServer > "$work/ports" &
server=$!
for ((i=0;i<100;i++)); do
    if [[ -s "$work/ports" ]]; then break; fi
    kill -0 "$server"
    sleep 0.1
done
read -r port directory < "$work/ports"
timeout 30s java -jar "$work/app.jar" "$port" "$directory" > "$work/ref"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run --allow-outgoing 127.0.0.1 --allow-dir "" "$work/app.wasm" -- "$port" "$directory" > "$work/out" || { cat "$work/out"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS external JRMP service factory (Java $release)"
done
