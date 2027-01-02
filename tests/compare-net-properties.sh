#!/usr/bin/env bash
# Compare selector results without connecting to any proxy or target.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
default_home="$work/xdg/unjw"
if [[ $(uname) == Darwin ]]; then default_home="$work/home/Library/Application Support/unjw"; fi
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/NetPropertiesProbe.java
jar cfe "$work/probe.jar" NetPropertiesProbe -C "$work/classes" .
if (($# == 0)); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    settings=$("$java" -XshowSettings:properties -version 2>&1)
    version=$(awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }' <<<"$settings")
    home=$(sed -n 's/^ *java.home = //p' <<<"$settings")
    dir=conf
    if [[ $version == 8 ]]; then dir=lib; fi
    # Only the reference JVM needs its modules. Never mount them in the guest.
    ref=$(mktemp -d "$work/ref.XXXXXXXX")
    guest=$(mktemp -d "$work/guest.XXXXXXXX")
    mkdir "$ref/$dir" "$guest/$dir"
    if [[ $dir == conf ]]; then ln -s "$home/lib" "$ref/lib"; fi
    for file in "$home/$dir/"*; do
        if [[ ${file##*/} != net.properties ]]; then ln -s "$file" "$ref/$dir/"; fi
    done
    "$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
    for mode in missing configured malformed; do
        case $mode in
            configured)
                printf '%s\n' 'http.proxyHost=ignored.invalid' 'http.proxyHost=fil\u0065.invalid' \
                    'http.proxyPort=0x1f90' 'https.proxyHost=secure.invalid' \
                    'http.nonProxyHosts=*.internal|private.*' 'ftp.proxyHost=ftp.invalid' \
                    'socksProxyHost=socks.invalid' >"$guest/$dir/net.properties" ;;
            malformed)
                printf '%s\n' 'http.proxyHost=prefix.invalid' 'bad=\u00zz' \
                    'http.proxyPort=9999' >"$guest/$dir/net.properties" ;;
        esac
        if [[ $mode != missing ]]; then cp "$guest/$dir/net.properties" "$ref/$dir/"; fi
        "$java" "-Djava.home=$ref" -jar "$work/probe.jar" >"$work/reference"
        "$cli" run --allow-dir "$guest::/jdk" -Djava.home=/jdk "$work/probe.wasm" >"$work/result"
        diff -u "$work/reference" "$work/result"
        if [[ $(uname) == Linux ]]; then
            profile="$guest-profile"
            mkdir -p "$profile/unjw/$dir"
            if [[ $mode != missing ]]; then
                cp "$guest/$dir/net.properties" "$profile/unjw/$dir/"
            fi
            XDG_CONFIG_HOME="$profile" "$cli" run --allow-dir "" "$work/probe.wasm" >"$work/result"
            diff -u "$work/reference" "$work/result"
        fi
        if [[ $mode == missing ]]; then
            cp "$work/reference" "$work/missing"
        elif [[ $mode == configured ]]; then
            HOME="$work/home" XDG_CONFIG_HOME="$work/xdg" "$cli" run --allow-dir "$guest::$default_home" "$work/probe.wasm" >"$work/result"
            diff -u "$work/reference" "$work/result"
            "$cli" run --allow-dir "" "-Djava.home=$guest" "$work/probe.wasm" >"$work/result"
            diff -u "$work/missing" "$work/result"
        fi
        echo "PASS NetPropertiesProbe Java $version ($mode)"
    done
done
