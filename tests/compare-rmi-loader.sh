#!/usr/bin/env bash
# Exercise the platform provider and archive SPI with independent VM instances.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/{RmiClassLoaderProbe,RmiProviderProbe}.java
mkdir -p "$work/classes/META-INF/services"
echo RmiProviderProbe >"$work/classes/META-INF/services/java.rmi.server.RMIClassLoaderSpi"
jar cfe "$work/app.jar" RmiProviderProbe -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    for mode in builtin service default 'RmiProviderProbe$Explicit'; do
        "$java" -jar "$work/app.jar" "$mode" >"$work/expected"
        "$cli" run "$work/app.wasm" -- "$mode" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS RMI loader $mode (Java $version)"
    done
done
