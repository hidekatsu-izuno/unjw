#!/usr/bin/env bash
# Compare only the five platform providers implemented by unjw.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/SecurityProviderOrderProbe.java
jar cfe "$work/probe.jar" SecurityProviderOrderProbe -C "$work/classes" .
mkdir "$work/config"
file="$work/config/order"
if (($# == 0)); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/app.wasm"
    sun=SUN
    jsse=SunJSSE
    ec=SunEC
    if [[ $version == 8 ]]; then
        sun=sun.security.provider.Sun
        jsse=com.sun.net.ssl.internal.ssl.Provider
        ec=sun.security.ec.SunEC
    fi
    for mode in defaults swap one absent gap duplicate unknown empty; do
        prefix='='
        : >"$file"
        case $mode in
            defaults) prefix= ;;
            swap) prefix=; printf 'security.provider.1=%s\nsecurity.provider.4=%s\n' "$jsse" "$sun" >"$file" ;;
            one) printf 'security.provider.1=%s\n' "$jsse" >"$file" ;;
            absent) printf 'security.provider.1=%s\n' "$ec" >"$file" ;;
            gap) printf 'security.provider.1=%s\nsecurity.provider.3=%s\n' "$sun" "$jsse" >"$file" ;;
            duplicate) printf 'security.provider.1=%s\nsecurity.provider.2=%s\nsecurity.provider.3=%s\n' "$jsse" "$jsse" "$sun" >"$file" ;;
            unknown) printf 'security.provider.1=missing.Provider\nsecurity.provider.2=%s\n' "$sun" >"$file" ;;
        esac
        "$java" "-Djava.security.properties=$prefix$file" -jar "$work/probe.jar" >"$work/reference"
        "$cli" run --allow-dir "$work/config::/config" "-Djava.security.properties=${prefix}/config/order" "$work/app.wasm" >"$work/guest"
        diff -u "$work/reference" "$work/guest"
        echo "PASS SecurityProviderOrderProbe Java $version ($mode)"
    done
done
