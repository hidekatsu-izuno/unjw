#!/usr/bin/env bash
# Check named-module access and negative caching from an unnamed caller.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/BundleInternalProbe.java
jar cfe "$work/probe.jar" BundleInternalProbe -C "$work/classes" .
if (($# == 0)); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    if ((version < 11)); then
        echo "SKIP BundleInternalProbe (Java $version exposes internal bundles)"
        continue
    fi
    target/debug/unjw wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
    for mode in default history locales; do
        "$java" -jar "$work/probe.jar" "$mode" >"$work/reference"
        target/debug/unjw run "$work/probe.wasm" -- "$mode" >"$work/guest"
        diff -u "$work/reference" "$work/guest"
        echo "PASS BundleInternalProbe (Java $version, $mode)"
    done
done
