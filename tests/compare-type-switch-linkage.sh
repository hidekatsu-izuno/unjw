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
    printf 'package optional; %s\n' "$2" >"$work/Token.java"
    javac --release "$version" -d "$work/$1" "$work/Token.java"
}
library original 'public class Token {}'
javac --release "$version" -cp "$work/original" -d "$work/app" tests/fixtures/TypeSwitchLinkageProbe.java
library inaccessible 'class Token {}'
library dependency 'class Parent {} public class Token extends Parent {}'
mv "$work/dependency/optional/Parent.class" "$work/Parent.class"
mkdir "$work/missing"
for scenario in missing inaccessible dependency original; do
    jar cfe "$work/app.jar" TypeSwitchLinkageProbe -C "$work/app" . -C "$work/$scenario" .
    "$java" -jar "$work/app.jar" >"$work/unused"
    "$java" -jar "$work/app.jar" exercise >"$work/ref"
    grep -qx 'calls 0' "$work/unused"
    grep -qx 'calls 9' "$work/ref"
    case "$scenario" in
        missing|dependency)
            [[ $(grep -c '^java.lang.NoClassDefFoundError:' "$work/ref") == 9 ]]
            [[ $(grep -c '^java.lang.ClassNotFoundException:' "$work/ref") == 3 ]]
            ;;
        inaccessible)
            [[ $(grep -c '^java.lang.IllegalAccessError:' "$work/ref") == 9 ]]
            ;;
        original)
            grep -qx 'second string hello' "$work/ref"
            grep -qx 'null array' "$work/ref"
            ;;
    esac
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" >"$work/out"
    diff -u "$work/unused" "$work/out"
    "$cli" run "$work/app.wasm" -- exercise >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS type switch $scenario (Java $version)"
done
