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
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/{RmiListServer,RmiLeaseServer,RmiLeaseProbe,SslRmiHandshakeProbe}.java
bash tests/rmi-test-keys.sh "$work"
(cd "$work/classes" && jar cfe "$work/app.jar" RmiLeaseProbe RmiLeaseProbe*.class SslRmiHandshakeProbe.class client.p12 trust.p12)
run_lease_client() {
    local result=$1 mode=$2 lease=$3 transport=$4 port
    shift 4
    : > "$work/server"
    local advertised=127.0.0.1
    if [[ $transport == route ]]; then advertised=127.0.0.2; fi
    java -Djava.rmi.server.hostname="$advertised" -Djava.rmi.dgc.leaseValue="$lease" \
         -Dsun.rmi.dgc.checkInterval=100 -cp "$work/classes" RmiLeaseServer "$transport" > "$work/server" &
    server=$!
    for ((i=0;i<100;i++)); do
        if [[ -s "$work/server" ]]; then break; fi
        kill -0 "$server"
        sleep 0.1
    done
    read -r port < "$work/server"
    "$@" "$port" "$mode" "$transport" > "$result"
    wait "$server"
    server=
    grep -Fx unreferenced "$work/server" >> "$result"
}
# A failed renewal cannot fall back to the one-second retry in time.
# A 60-second lease cannot expire during the server's 20-second deadline.
transports=(route tcp TLSv1.2 TLSv1.3)
run_lease_client "$work/ref-reconnect" reconnect 4000 route java -jar "$work/app.jar"
for transport in "${transports[@]}"; do
    run_lease_client "$work/ref-renew-$transport" renew 800 "$transport" java -jar "$work/app.jar"
    run_lease_client "$work/ref-clean-$transport" clean 60000 "$transport" java -jar "$work/app.jar"
done
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    run_lease_client "$work/out" reconnect 4000 route target/debug/unjw run --allow-outgoing 127.0.0.1 --allow-dir "" "$work/app.wasm" --
    diff -u "$work/ref-reconnect" "$work/out"
    echo "PASS JRMP factory reconnect (Java $release)"
    for transport in "${transports[@]}"; do
        run_lease_client "$work/out" renew 800 "$transport" target/debug/unjw run --allow-outgoing 127.0.0.1 --allow-dir "" "$work/app.wasm" --
        diff -u "$work/ref-renew-$transport" "$work/out"
        run_lease_client "$work/out" clean 60000 "$transport" target/debug/unjw run --allow-outgoing 127.0.0.1 --allow-dir "" "$work/app.wasm" --
        diff -u "$work/ref-clean-$transport" "$work/out"
        echo "PASS JRMP lease renewal and release ($transport, Java $release)"
    done
done
