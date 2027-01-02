#!/usr/bin/env bash
# Compare provider selection with and without each built-in provider.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ProviderAvailabilityProbe.java
jar cfe "$work/app.jar" ProviderAvailabilityProbe -C "$work/classes" .
mkdir "$work/config"
if (($# == 0)); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    providers=(SUN SunJSSE SunEC SunJCE SunRsaSign)
    if [[ $version == 8 ]]; then
        providers=(sun.security.provider.Sun com.sun.net.ssl.internal.ssl.Provider sun.security.ec.SunEC com.sun.crypto.provider.SunJCE sun.security.rsa.SunRsaSign)
    fi
    for mode in defaults empty "${providers[@]}" jsse-first; do
        file="$work/config/order"
        : >"$file"
        prefix='='
        case $mode in
            defaults) prefix= ;;
            empty) ;;
            jsse-first)
                printf 'security.provider.1=%s\nsecurity.provider.2=%s\nsecurity.provider.3=%s\n' \
                    "${providers[1]}" "${providers[4]}" "${providers[0]}" >"$file" ;;
            *) printf 'security.provider.1=%s\n' "$mode" >"$file" ;;
        esac
        args=()
        if [[ $version == 8 && $mode != defaults && $mode != "${providers[0]}" && $mode != jsse-first ]]; then
            args=(asymmetric-only)
        fi
        "$java" "-Djava.security.properties=$prefix$file" -jar "$work/app.jar" "${args[@]}" >"$work/reference"
        "$cli" run --allow-dir "$work/config::/config" "-Djava.security.properties=${prefix}/config/order" "$work/app.wasm" -- "${args[@]}" >"$work/guest"
        diff -u "$work/reference" "$work/guest"
        echo "PASS ProviderAvailabilityProbe Java $version ($mode)"
    done
done
