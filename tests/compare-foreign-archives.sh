#!/usr/bin/env bash
# Compare a binary resource and its decoder in ordinary and executable archives.
set -euo pipefail
loader=
if [[ $# -gt 0 && $1 != --multi-release ]]; then loader=$(realpath "$1"); fi
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -d "$work/classes" tests/fixtures/ForeignArchiveProbe.java
printf '\003\000\000\000\052\377\377\377\376\001\002\003\004' >"$work/classes/records.bin"
if [[ ${1:-} == --multi-release ]]; then
    shift
    if (( $# != 0 && $# != 5 )); then
        echo "usage: $0 --multi-release [java8 java11 java17 java21 java25]" >&2
        exit 2
    fi
    root="$work/multi"
    overlay="$root/META-INF/versions/25"
    mkdir -p "$overlay"
    javac --release 8 -Xlint:-options -d "$root" tests/fixtures/foreign-base/ForeignArchiveProbe.java
    cp "$work/classes/records.bin" "$root/"
    cp "$work/classes/"*.class "$overlay/"
    printf 'Main-Class: ForeignArchiveProbe\nMulti-Release: true\n' >"$work/multi.mf"
    jar cfm "$work/multi.jar" "$work/multi.mf" -C "$root" .
    for release in 8 11 17 21 25; do
        if (( $# )); then
            actual=$("$1" -XshowSettings:properties -version 2>&1 |
                awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
            if [[ $actual != "$release" ]]; then
                echo "Expected Java $release, got $actual from $1" >&2
                exit 2
            fi
            options=()
            if [[ $release == 25 ]]; then options+=(--enable-native-access=ALL-UNNAMED); fi
            "$1" "${options[@]}" -jar "$work/multi.jar" >"$work/ref-$release"
            shift
        else
            "$java" --enable-native-access=ALL-UNNAMED -Djdk.util.jar.version="$release" -jar "$work/multi.jar" >"$work/ref-$release"
        fi
        "$cli" wasm --java-version "$release" "$work/multi.jar" -o "$work/$release.wasm"
    done
    grep -qx "stream 3 16909100" "$work/ref-8"
    grep -qx "3 16909100 1" "$work/ref-25"
    mv "$work/multi.jar" "$work/multi.saved"
    for release in 8 11 17 21 25; do
        "$cli" run "$work/$release.wasm" >"$work/out"
        diff -u "$work/ref-$release" "$work/out"
        echo "PASS ForeignArchiveProbe (multi-release JAR, Java $release)"
    done
    exit 0
fi
compare_archive() {
    "$java" --enable-native-access=ALL-UNNAMED -jar "$1" >"$work/expected"
    "$cli" wasm --java-version 25 "$1" -o "$work/$2.wasm"
    mv "$1" "$work/$2.saved"
    "$cli" run "$work/$2.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS ForeignArchiveProbe ($2)"
}
jar cfe "$work/app.jar" ForeignArchiveProbe -C "$work/classes" .
compare_archive "$work/app.jar" JAR
if [[ -z $loader ]]; then exit 0; fi
(cd "$work" && jar xf "$loader" org)
launcher=org.springframework.boot.loader
if [[ -f "$work/org/springframework/boot/loader/launch/JarLauncher.class" ]]; then launcher+=.launch; fi
mkdir "$work/library"
mv "$work/classes/"{NetworkDecoder.class,Decoder.class,records.bin} "$work/library/"
for layout in BOOT-INF WEB-INF; do
    entry=JarLauncher ext=jar
    if [[ $layout == WEB-INF ]]; then entry=WarLauncher ext=war; fi
    mkdir -p "$work/$layout/lib"
    cp -r "$work/classes" "$work/$layout/classes"
    jar cf "$work/$layout/lib/decoder.jar" -C "$work/library" .
    printf 'Main-Class: %s.%s\nStart-Class: ForeignArchiveProbe\n' "$launcher" "$entry" >"$work/manifest"
    jar c0fm "$work/app.$ext" "$work/manifest" -C "$work" org -C "$work" "$layout"
    compare_archive "$work/app.$ext" "$entry"
done
