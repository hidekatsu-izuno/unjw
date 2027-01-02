#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
library() {
    printf 'package optional; %s\n' "$2" >"$work/Color.java"
    javac --release "$version" -d "$work/$1" "$work/Color.java"
}
library original 'public enum Color { RED { public String toString() { return "blue"; } }, BLUE, GREEN }'
javac --release "$version" -cp "$work/original" -d "$work/app" tests/fixtures/EnumSwitchEvolutionProbe.java
library changed 'public enum Color { BLUE, GREEN, YELLOW }'
library inaccessible 'enum Color { RED, BLUE }'
library replaced 'public class Color {}'
library broken 'interface Marker {} public enum Color implements Marker { RED, BLUE }'
mkdir -p "$work/dependency/optional" "$work/missing"
cp "$work/broken/optional/Color.class" "$work/dependency/optional/"
for scenario in dependency missing original changed inaccessible replaced; do
    args=()
    case "$scenario" in original|changed|inaccessible) args=(colors) ;; esac
    jar cfe "$work/app.jar" EnumSwitchEvolutionProbe -C "$work/app" . -C "$work/$scenario" .
    "$java" -jar "$work/app.jar" "${args[@]}" >"$work/ref"
    grep -qx 'guards 4' "$work/ref"
    if [[ $scenario == dependency ]]; then
        [[ $(grep -cx 'missing optional/Marker' "$work/ref") == 2 ]]
        [[ $(grep -Fxc 'java.lang.ClassNotFoundException: optional.Marker' "$work/ref") == 2 ]]
        [[ $(grep -cx 'other blue' "$work/ref") == 2 ]]
    else
        [[ $(grep -cx 'other red' "$work/ref") == 2 ]]
    fi
    case "$scenario" in
        original) printf 'red\nblue\nother\n' >"$work/colors" ;;
        changed) printf 'blue\nother\nother\n' >"$work/colors" ;;
        inaccessible) printf 'other\nother\n' >"$work/colors" ;;
        *) : >"$work/colors" ;;
    esac
    sed '1,/^guards /d' "$work/ref" | diff -u "$work/colors" -
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" -- "${args[@]}" >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS qualified enum switch $scenario (Java $version)"
done
