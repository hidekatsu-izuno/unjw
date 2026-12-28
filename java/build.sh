#!/usr/bin/env bash
# Build exactly the optional libraries requested, outside the Rust build.
set -euo pipefail
cd "$(dirname "$0")"
if (( $# == 0 )); then
    echo 'Usage: java/build.sh remote-rmi|swing|swing-models [...]' >&2
    exit 2
fi
out=../target/java
mkdir -p "$out"
work=$(mktemp -d "$out/build.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
for lib in "$@"; do
    sources="$work/sources"
    case "$lib" in
        swing) options=(--patch-module java.desktop=swing/src/main/java) ;;
        swing-models) options=(--release 8); sources=swing/swing-models.list ;;
        remote-rmi) options=(--release 11) ;;
        *) echo "Unknown library: $lib" >&2; exit 2 ;;
    esac
    if [[ $lib != swing-models ]]; then
        find "$lib/src/main/java" -name '*.java' -print | LC_ALL=C sort >"$sources"
    fi
    javac "${options[@]}" -encoding UTF-8 -Xlint:-options -proc:none -d "$work/$lib" @"$sources"
    if [[ $lib == swing ]]; then
        while IFS= read -r file; do
            dest="$work/$lib/${file#swing/src/main/java/}"
            mkdir -p "$(dirname "$dest")"
            cp "$file" "$dest"
        done < <(find swing/src/main/java -type f ! -name '*.java')
    fi
    mkdir -p "$work/$lib/META-INF"
    module=${lib%-models}
    cp "$module/LICENSE" "$work/$lib/META-INF/LICENSE"
    if [[ -f $module/ADDITIONAL_LICENSE_INFO ]]; then
        cp "$module/ADDITIONAL_LICENSE_INFO" "$work/$lib/META-INF/"
    fi
    jar cf "$work/unjw-$lib.jar" -C "$work/$lib" .
    mv "$work/unjw-$lib.jar" "$out/"
    echo "target/java/unjw-$lib.jar"
done
