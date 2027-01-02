#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    {
        echo 'class ModernCharacterProbe { static void run() {'
        if (( release >= 11 )); then
            echo 'System.out.println(Character.toString(0x1f600));'
            echo 'try { Character.toString(-1); } catch (IllegalArgumentException e) { System.out.println("invalid"); }'
        fi
        if (( release >= 21 )); then
            cat <<'JAVA'
        for (int cp : new int[]{-1, '#', 'a', 0xa9, 0x200d, 0x2764, 0xfe0f, 0x1f3fd,
                                0x1f44b, 0x1f600, 0x1f1ea, 0xe0020, 0x110000}) {
            System.out.println(Character.isEmoji(cp));
            System.out.println(Character.isEmojiPresentation(cp));
            System.out.println(Character.isEmojiModifier(cp));
            System.out.println(Character.isEmojiModifierBase(cp));
            System.out.println(Character.isEmojiComponent(cp));
            System.out.println(Character.isExtendedPictographic(cp));
        }
JAVA
        fi
        echo '} }'
    } > "$work/ModernCharacterProbe.java"
    javac --release "$release" -Xlint:-options -d "$work" tests/fixtures/CharacterTraversalProbe.java "$work/ModernCharacterProbe.java"
    jar cfe "$work/app.jar" CharacterTraversalProbe -C "$work" CharacterTraversalProbe.class -C "$work" ModernCharacterProbe.class
    java -jar "$work/app.jar" > "$work/ref"
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS Character traversal and properties (Java $release)"
done
