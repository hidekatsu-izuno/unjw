#!/usr/bin/env bash
# Each selection gets a fresh runtime so that initialization failures cannot leak.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
sources=(tests/fixtures/JaxpFactorySelectionProbe.java)
javac --release 8 -Xlint:-options -d "$work/base" "${sources[@]}"
jar cfe "$work/base.jar" JaxpFactorySelectionProbe -C "$work/base" .
javac --release 11 -Xlint:-options -d "$work/modern" "${sources[@]}" tests/fixtures/JaxpDefaultFactoryProbe.java
jar cfe "$work/modern.jar" JaxpDefaultFactoryProbe -C "$work/modern" .
if (($# == 0)); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    settings=$("$java" -XshowSettings:properties -version 2>&1)
    version=$(awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }' <<<"$settings")
    home=$(sed -n 's/^ *java.home = //p' <<<"$settings")
    ref=$(mktemp -d "$work/ref.XXXXXXXX")
    guest=$(mktemp -d "$work/guest.XXXXXXXX")
    choices=(schema-auto schema-named transform-auto transform-named)
    if [[ $version == 8 ]]; then
        dir=lib
        jar=base
    else
        dir=conf
        jar=modern
        choices+=(schema-default transform-default)
        ln -s "$home/lib" "$ref/lib"
    fi
    mkdir "$ref/$dir" "$guest/$dir"
    for file in "$home/$dir/"*; do
        if [[ ${file##*/} != jaxp.properties ]]; then ln -s "$file" "$ref/$dir/"; fi
    done
    "$cli" wasm --java-version "$version" "$work/$jar.jar" -o "$work/app.wasm"
    for mode in configured malformed; do
        config="$guest/$dir/jaxp.properties"
        printf '%s\n' 'javax.xml.accessExternalSchema=http' 'javax.xml.accessExternalStylesheet=file' >"$config"
        if [[ $mode == malformed ]]; then printf '%s\n' 'bad=\u00xx' >>"$config"; fi
        cp "$config" "$ref/$dir/"
        for choice in "${choices[@]}"; do
            "$java" "-Djava.home=$ref" -jar "$work/$jar.jar" "$choice" >"$work/reference"
            "$cli" run --allow-dir "$guest::/jdk" -Djava.home=/jdk "$work/app.wasm" -- "$choice" >"$work/result"
            diff -u "$work/reference" "$work/result"
            echo "PASS JAXP Java $version ($mode $choice)"
        done
    done
done
