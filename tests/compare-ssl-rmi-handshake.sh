#!/usr/bin/env bash
# Exercise both directions with a fresh client and server certificate.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=SslRmiHandshakeProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
bash tests/rmi-test-keys.sh "$work"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    python3 tests/ssl-rmi-handshake.py "$java" "$cli" "$work" "$release"
done
