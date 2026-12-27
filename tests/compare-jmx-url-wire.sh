#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/JmxUrlWire{Probe,Writer}.java
jar cfe "$work/app.jar" JmxUrlWireProbe -C "$work/classes" JmxUrlWireProbe.class
if (( $# == 0 )); then set -- java; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ {sub(/^1\./, "", $3); print $3}')
    opens=()
    if (( version >= 9 )); then
        opens=(--add-opens java.management/javax.management.remote=ALL-UNNAMED)
    fi
    "$java" -jar "$work/app.jar" >"$work/good"
    "$java" "${opens[@]}" -cp "$work/classes" JmxUrlWireWriter >"$work/extra"
    mapfile -t good <"$work/good"
    mapfile -t extra <"$work/extra"
    "$java" -jar "$work/app.jar" "${good[@]}" "${extra[@]}" >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "" "$work/app.wasm" >"$work/guest"
    mapfile -t guest <"$work/guest"
    "$java" -jar "$work/app.jar" "${guest[@]}" "${extra[@]}" >"$work/from-guest"
    diff -u "$work/expected" "$work/from-guest"
    "$cli" run --allow-dir "" "$work/app.wasm" -- "${good[@]}" "${extra[@]}" >"$work/from-jvm"
    diff -u "$work/expected" "$work/from-jvm"
    echo "PASS JMXServiceURL object streams (Java $version)"
    if [[ $(uname -s) == Linux && -f /proc/net/if_inet6 ]]; then
        "$java" -jar "$work/app.jar" scope >"$work/scope"
        "$cli" run --allow-dir "" "$work/app.wasm" -- scope >"$work/out"
        diff -u "$work/scope" "$work/out"
        "$cli" run --allow-outgoing 127.0.0.1 --allow-dir "" "$work/app.wasm" -- scope >"$work/restricted"
        printf '%s\n' 'Bad IPv6 address: ::1%lo' 'Bad IPv6 address: fe80::1%lo' \
            'Bad IPv6 address: ::1%no_such_interface_42' 'service:jmx:rmi://[::1%3]' >"$work/hidden"
        diff -u "$work/hidden" "$work/restricted"
        echo "PASS JMXServiceURL named and restricted scopes (Java $version)"
    fi
done
