#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=CryptoInterfacesProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/probe.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -jar "$work/probe.jar" >"$work/expected"
    "$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
    "$cli" run "$work/probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $release)"
    if (( release >= 25 )); then
        javac --release 25 -d "$work/asymmetric" tests/fixtures/AsymmetricKeyProbe.java
        jar cfe "$work/key.jar" AsymmetricKeyProbe -C "$work/asymmetric" .
        "$java" -jar "$work/key.jar" >"$work/expected"
        "$cli" wasm --java-version "$release" "$work/key.jar" -o "$work/key.wasm"
        "$cli" run "$work/key.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS AsymmetricKeyProbe (Java $release)"
    fi
done
