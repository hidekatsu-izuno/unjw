#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
java=${UNJW_REFERENCE_JAVA:-java}
reference=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
version=${UNJW_JAVA_VERSION:-$reference}
if [[ $version != "$reference" ]]; then
    echo "Expected Java $version but $java reports Java $reference" >&2
    exit 2
fi
cli=target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then
    set -- NioProviderDiscoveryProbe NioProviderFailureProbe InheritedChannelProbe \
        NioOptionsProbe NioPipeProbe NioDatagramProbe \
        NioChannelSpiProbe AsyncProviderProbe SelectorProbe \
        AsyncSocketOptionsProbe AsynchronousChannelGroupProbe ServerSocketChannelProbe
    if (( version >= 11 )); then
        set -- "$@" SelectorCancellationProbe SelectorActionProbe
    fi
fi
failed=0
for probe in "$@"; do
    out="$work/$probe"
    main=$probe
    if [[ $probe == NioProviderDiscoveryProbe ]]; then
        if (( version >= 15 )); then
            main=NioProviderFamilyProbe
        fi
        services="$out/META-INF/services"
        mkdir -p "$services"
        echo 'NioProviderDiscoveryProbe$Installed' >"$services/java.nio.channels.spi.SelectorProvider"
        echo 'NioProviderDiscoveryProbe$Async' >"$services/java.nio.channels.spi.AsynchronousChannelProvider"
    fi
    if javac --release "$version" -sourcepath tests/fixtures -d "$out" "tests/fixtures/$main.java" &&
       jar cfe "$out.jar" "$main" -C "$out" . &&
       timeout 30s "$java" -jar "$out.jar" >"$out.expected" &&
       timeout 180s "$cli" wasm --java-version "$version" "$out.jar" -o "$out.wasm" &&
       mv "$out.jar" "$out.saved" &&
       timeout 360s "$cli" run "$out.wasm" >"$out.actual" &&
       diff -u "$out.expected" "$out.actual"; then
        echo "PASS $probe (Java $version)"
    else
        echo "FAIL $probe (Java $version)" >&2
        failed=1
    fi
done
exit "$failed"
