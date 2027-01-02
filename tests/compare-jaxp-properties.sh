#!/usr/bin/env bash
# Compare factory configuration and local stylesheet access without network I/O.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
default_home="$work/xdg/unjw"
if [[ $(uname) == Darwin ]]; then default_home="$work/home/Library/Application Support/unjw"; fi
probe=JaxpPropertiesProbe
key=javax.xml.accessExternalStylesheet
if [[ ${1-} == --schema ]]; then
    shift
    probe=JaxpSchemaPropertiesProbe
    key=javax.xml.accessExternalSchema
fi
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/probe.jar" "$probe" -C "$work/classes" .
if (($# == 0)); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    settings=$("$java" -XshowSettings:properties -version 2>&1)
    version=$(awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }' <<<"$settings")
    home=$(sed -n 's/^ *java.home = //p' <<<"$settings")
    dir=conf
    if [[ $version == 8 ]]; then dir=lib; fi
    ref=$(mktemp -d "$work/ref.XXXXXXXX")
    guest=$(mktemp -d "$work/guest.XXXXXXXX")
    mkdir "$ref/$dir" "$guest/$dir"
    echo '<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="i">ok</xsl:template></xsl:stylesheet>' >"$guest/part.xsl"
    if [[ $dir == conf ]]; then ln -s "$home/lib" "$ref/lib"; fi
    for file in "$home/$dir/"*; do
        if [[ ${file##*/} != jaxp.properties ]]; then ln -s "$file" "$ref/$dir/"; fi
    done
    "$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
    for mode in missing configured custom system empty malformed; do
        options=()
        refargs=()
        args=()
        case $mode in
            configured)
                printf '%s\n' "$key=ignored" \
                    "$key="'fil\u0065' \
                    'javax.xml.accessExternalDTD=' >"$guest/$dir/jaxp.properties" ;;
            custom)
                echo "$key=jar" >"$guest/extra.properties"
                if [[ $probe == JaxpSchemaPropertiesProbe ]]; then
                    echo 'javax.xml.accessExternalStylesheet=ftp' >>"$guest/extra.properties"
                fi
                refargs=("file:$guest/main.xsl" "$guest/extra.properties")
                args=(file:/jdk/main.xsl /jdk/extra.properties) ;;
            system)
                refargs=("file:$guest/main.xsl")
                args=(file:/jdk/main.xsl)
                options=(-Djavax.xml.accessExternalDTD=http "-D$key=") ;;
            empty)
                : >"$guest/$dir/jaxp.properties" ;;
            malformed)
                printf '%s\n' "$key=prefix" 'bad=\u00xx' \
                    'javax.xml.accessExternalDTD=tail' >"$guest/$dir/jaxp.properties" ;;
        esac
        if [[ $mode != missing ]]; then cp "$guest/$dir/jaxp.properties" "$ref/$dir/"; fi
        "$java" "-Djava.home=$ref" "${options[@]}" -jar "$work/probe.jar" "${refargs[@]}" >"$work/reference"
        "$cli" run --allow-dir "$guest::/jdk" -Djava.home=/jdk "${options[@]}" "$work/probe.wasm" -- "${args[@]}" >"$work/result"
        diff -u "$work/reference" "$work/result"
        if [[ $(uname) == Linux ]]; then
            profile="$guest-profile"
            mkdir -p "$profile/unjw/$dir"
            if [[ $mode != missing ]]; then
                cp "$guest/$dir/jaxp.properties" "$profile/unjw/$dir/"
            fi
            XDG_CONFIG_HOME="$profile" "$cli" run --allow-dir "$guest::/jdk" "${options[@]}" "$work/probe.wasm" -- "${args[@]}" >"$work/result"
            diff -u "$work/reference" "$work/result"
        fi
        if [[ $mode == missing ]]; then
            cp "$work/reference" "$work/missing"
        elif [[ $mode == configured ]]; then
            HOME="$work/home" XDG_CONFIG_HOME="$work/xdg" "$cli" run --allow-dir "$guest::$default_home" "$work/probe.wasm" >"$work/result"
            diff -u "$work/reference" "$work/result"
            "$cli" run --allow-dir "" "-Djava.home=$guest" "$work/probe.wasm" >"$work/result"
            diff -u "$work/missing" "$work/result"
            if [[ $probe == JaxpPropertiesProbe ]]; then
                "$java" "-Djava.home=$ref" -jar "$work/probe.jar" "file:$guest/main.xsl" >"$work/allowed"
                grep -qx included "$work/allowed"
                "$cli" run --allow-dir "$guest::/jdk" -Djava.home=/jdk "$work/probe.wasm" -- file:/jdk/main.xsl >"$work/result"
                diff -u "$work/allowed" "$work/result"
            fi
        fi
        echo "PASS $probe Java $version ($mode)"
    done
done
