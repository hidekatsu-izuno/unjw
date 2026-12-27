#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- 25 11 8; fi
for release in "$@"; do
    reference=java
    if (( release < 25 )) && [[ -n ${UNJW_BUILDER_JAVA21:-} ]]; then
        reference=$UNJW_BUILDER_JAVA21
    fi
    {
        echo 'class BuilderModernProbe { static void run() {'
        if (( release >= 11 )); then
            cat <<'JAVA'
            StringBuilder x = new StringBuilder("abc");
            System.out.println(x.compareTo(new StringBuilder("abq")));
            System.out.println(new StringBuffer("aa").compareTo(new StringBuffer("a")));
            System.out.println(((Comparable<StringBuilder>)x).compareTo(new StringBuilder("abc")));
            System.out.println(CharSequence.compare(x, new StringBuilder("az")));
            System.out.println(CharSequence.compare(x, new StringBuffer("ab")));
            System.out.println(CharSequence.compare("s", "a"));
            try { CharSequence.compare(null, null); } catch (NullPointerException e) { System.out.println("null"); }
JAVA
        fi
        if (( release >= 21 )); then
            cat <<'JAVA'
            StringBuffer z = new StringBuffer("q");
            System.out.println(z.repeat(z, 3).repeat(0x1f603, 2).toString());
            StringBuilder y = new StringBuilder("p");
            System.out.println(y.repeat("xyz", 5).repeat((CharSequence) null, 2).repeat('a', 4).toString());
            System.out.println(y.repeat(-1, 0) == y);
            try { z.repeat(-1, 1); } catch (IllegalArgumentException e) { System.out.println("bad point"); }
            try { y.repeat("x", -1); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
JAVA
        fi
        echo '}'
        if (( release >= 25 )); then
            echo 'static String capacity(int capacity) { return "/" + capacity; }'
        else
            # The reference VM is Java 25, whose floating append reserves
            # the maximum width. Older releases grow at different points.
            echo 'static String capacity(int capacity) { return ""; }'
        fi
        if (( release >= 25 )) || [[ $reference != java ]]; then
            echo 'static String growth(int capacity) { return "/" + capacity; }'
        else
            # JDK 25 changed combined Latin-1 inflation and buffer growth.
            echo 'static String growth(int capacity) { return ""; }'
        fi
        echo '}'
    } > "$work/BuilderModernProbe.java"
    javac --release "$release" -Xlint:-options -d "$work" tests/fixtures/BuilderExtraProbe.java "$work/BuilderModernProbe.java"
    jar cfe "$work/app.jar" BuilderExtraProbe -C "$work" BuilderExtraProbe.class -C "$work" BuilderModernProbe.class
    "$reference" -jar "$work/app.jar" > "$work/ref"
    target/debug/unjw compile --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out" || { cat "$work/out"; exit 1; }
    diff -au "$work/ref" "$work/out"
    echo "PASS StringBuilder, StringBuffer and CharSequence (Java $release)"
done
