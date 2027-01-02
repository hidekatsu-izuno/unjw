#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    if (( release >= 11 )); then
        cat > "$work/NameRoundTrip.java" <<'JAVA'
class NameRoundTrip {
    static void check(int cp, String name) {
        if (Character.codePointOf(" \t" + name.toLowerCase(java.util.Locale.ROOT) + " ") != cp)
            throw new AssertionError(name);
    }
    static void invalid() {
        try { Character.codePointOf(null); } catch (NullPointerException expected) { System.out.println("null"); }
        for (String name : new String[]{"", "Latin capital letter a 41", "Private use area 0041", "bad name"}) {
            try { Character.codePointOf(name); } catch (IllegalArgumentException expected) {
                System.out.println("invalid");
            }
        }
    }
}
JAVA
    else
        echo 'class NameRoundTrip { static void check(int cp, String name) {} static void invalid() {} }' > "$work/NameRoundTrip.java"
    fi
    javac --release "$release" -Xlint:-options -d "$work" tests/fixtures/CharacterNamesProbe.java "$work/NameRoundTrip.java"
    jar cfe "$work/app.jar" CharacterNamesProbe -C "$work" CharacterNamesProbe.class -C "$work" NameRoundTrip.class
    java -jar "$work/app.jar" > "$work/ref"
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS Character names (Java $release)"
done
