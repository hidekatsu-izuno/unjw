#!/usr/bin/env bash
# Both search modes see the same declarations, but not the same candidates.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
{
    cat <<'JAVA'
import java.lang.reflect.*;
public class SharedLookup {
    public static class Base<T> {
        public T result() { return null; }
        public void also(int value) {}
        public int inherited;
    }
    public static class Child extends Base<String> {
        public String result() { return ""; }
        private void also(String value) {}
        public void also(double value) {}
        private int hidden;
        private void hidden() {}
JAVA
    for ((i=0;i<210;i++)); do
        echo "        public int field$i; public void method$i(int arg, String s) {}"
    done
    cat <<'JAVA'
    }
    static void method(Class<?> owner, String name, boolean declared, Class<?>... params) {
        try {
            Method m = declared ? owner.getDeclaredMethod(name, params) : owner.getMethod(name, params);
            System.out.println(m.getDeclaringClass().getName() + "." + m.getName() + ":" + m.getReturnType().getName());
        } catch (NoSuchMethodException e) {
            System.out.println("missing method " + name);
        }
    }
    static void field(Class<?> owner, String name, boolean declared) {
        try {
            Field f = declared ? owner.getDeclaredField(name) : owner.getField(name);
            System.out.println(f.getDeclaringClass().getName() + "." + f.getName());
        } catch (NoSuchFieldException e) {
            System.out.println("missing field " + name);
        }
    }
    public static void main(String[] args) {
        Class<?> c = Child.class;
        for (int i=0; i<3; i++) {
            boolean declared = ((i + args.length) & 1) == 0;
            for (int n=0; n<=210; n++) {
                method(c, "method" + n, declared, int.class, String.class);
                field(c, "field" + n, declared);
            }
            method(c, "method209", declared, String.class, int.class);
            method(c, "hidden", declared);
            method(c, "result", declared);
            method(c, "also", declared, String.class);
            method(c, "also", declared, int.class);
            method(c, "also", declared, double.class);
            field(c, "inherited", declared);
            field(c, "hidden", declared);
        }
    }
}
JAVA
} > "$work/SharedLookup.java"
javac --release 8 -d "$work/classes" "$work/SharedLookup.java"
jar cfe "$work/app.jar" SharedLookup -C "$work/classes" .
cli=target/debug/unjw
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
for first in declared public; do
    args=()
    if [[ $first == public ]]; then args=(public); fi
    java -jar "$work/app.jar" "${args[@]}" > "$work/ref"
    "$cli" run "$work/app.wasm" -- "${args[@]}" > "$work/out"
    diff -u "$work/ref" "$work/out"
done
echo "PASS reflection lookup in both orders ($(wc -c <"$work/app.wasm") bytes)"
