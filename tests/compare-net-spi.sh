#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for probe in NetUrlProviderProbe NetResolverProbe; do
    classes="$work/$probe"
    services="$classes/META-INF/services"
    mkdir -p "$services"
    if [[ $probe == NetUrlProviderProbe ]]; then
        release=11
        printf '%s\n' 'NetUrlProviderProbe$First' 'NetUrlProviderProbe$Second' >"$services/java.net.spi.URLStreamHandlerProvider"
    else
        release=21
        echo 'NetResolverProbe$Provider' >"$services/java.net.spi.InetAddressResolverProvider"
    fi
    javac --release "$release" -d "$classes" "tests/fixtures/$probe.java"
    jar cfe "$work/$probe.jar" "$probe" -C "$classes" .
    for java in "$@"; do
        version=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
        if (( version < release )); then continue; fi
        "$java" -jar "$work/$probe.jar" >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
        "$cli" run "$work/$probe.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
    done
done
