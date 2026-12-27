#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
server=
cleanup() {
    if [[ -n $server ]]; then
        kill "$server" 2>/dev/null || true
        wait "$server" 2>/dev/null || true
    fi
    rm -rf "$work"
}
trap cleanup EXIT
cli=target/debug/unjw
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/{RmiListServer,JmxExternalServer,SslRmiHandshakeProbe}.java
main=JmxExternalProbe
server_args=()
if [[ ${1:-} == --tls ]]; then
    shift
    main=JmxExternalTlsProbe
    server_args=(tls)
    bash tests/rmi-test-keys.sh "$work"
    mkdir -p "$work/guest"
    cp "$work/classes"/{client.p12,trust.p12,SslRmiHandshakeProbe.class} "$work/guest/"
    javac --release 8 -Xlint:-options -cp "$work/guest" -d "$work/guest" tests/fixtures/{JmxExternalProbe,JmxExternalTlsProbe}.java
else
    javac --release 8 -Xlint:-options -d "$work/guest" tests/fixtures/JmxExternalProbe.java
fi
jar cfe "$work/app.jar" "$main" -C "$work/guest" .
java -Djava.rmi.server.hostname=127.0.0.1 -cp "$work/classes" JmxExternalServer "${server_args[@]}" >"$work/port" &
server=$!
for ((i=0; i<150; i++)); do
    [[ -s $work/port ]] && break
    kill -0 "$server"
    sleep .1
done
read -r port <"$work/port"
for mode in registry jndi; do
    timeout 45s java -jar "$work/app.jar" "$port" "$mode" >"$work/$mode"
done
if (( $# == 0 )); then set -- 25; fi
for version in "$@"; do
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    for mode in registry jndi; do
        timeout 600s "$cli" run --allow-outgoing 127.0.0.1 --allow-dir "" "$work/app.wasm" -- "$port" "$mode" >"$work/actual" || {
            diff -u "$work/$mode" "$work/actual" || true
            exit 1
        }
        diff -u "$work/$mode" "$work/actual"
        echo "PASS external JMX client $main $mode Java $version"
    done
done
