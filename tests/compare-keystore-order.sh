#!/usr/bin/env bash
# Verify preferred, named and supplied providers on the same guest registry.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
if (($# == 0)); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    probes=(KeyStoreOrderProbe KeyStoreProviderProbe SignatureProviderOrderProbe)
    if ((version >= 21)); then probes+=(KeyStoreSpiProbe); fi
    for probe in "${probes[@]}"; do
        [[ -z ${PROBE:-} || $PROBE == "$probe" ]] || continue
        if [[ ! -f "$work/$probe.jar" ]]; then
            release=8
            if [[ $probe == KeyStoreSpiProbe ]]; then release=21; fi
            javac --release "$release" -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
            jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
        fi
        "$java" -jar "$work/$probe.jar" >"$work/reference"
        "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/app.wasm"
        "$cli" run --allow-dir "" "$work/app.wasm" >"$work/guest"
        diff -u "$work/reference" "$work/guest"
        echo "PASS $probe Java $version"
    done
done
