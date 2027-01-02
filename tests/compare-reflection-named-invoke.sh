#!/usr/bin/env bash
# Keep enumeration broad while varying how the Method reaching invoke is selected.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
modes=(literal dynamic)
if [[ ${1-} == --literal || ${1-} == --dynamic ]]; then
    modes=("${1#--}")
    shift
fi
if (($# == 0)); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
{
    cat <<'JAVA'
public class Methods {
    public String label() { return "label"; }
    public String label(int n) { return "overload " + n; }
    private String hidden() { return "hidden"; }
    public static String alternate() { return "alternate"; }
    public static class Child extends Methods {
        public String label() { return "override"; }
    }
JAVA
    for ((i=0; i<350; ++i)); do
        echo "    public int extra$i(int n) { return $i + n; }"
    done
    echo '}'
} >"$work/Methods.java"
for mode in "${modes[@]}"; do
    {
        cat <<'JAVA'
import java.lang.reflect.Method;
public class NamedInvoke {
    public static void main(String[] args) throws Exception {
        Class<?> type = Methods.class;
        System.out.println(type.getDeclaredMethods().length);
        Methods value = new Methods.Child();
        Method selected = type.getMethod("label", (Class<?>[]) null);
        if (selected != null) System.out.println(selected.invoke(value, (Object[]) null));
        System.out.println(type.getMethod("label", int.class).invoke(value, 8));
        Method hidden = type.getDeclaredMethod("hidden");
        hidden.setAccessible(true);
        System.out.println(hidden.invoke(value));
        for (int i = 0; i < 2; i++) {
            String name = i == 0 ? "alternate" : "label";
            System.out.println(type.getMethod(name).invoke(value));
        }
JAVA
        if [[ $mode == dynamic ]]; then
            cat <<'JAVA'
        Method choice = args.length == 0 ? selected : type.getMethod(args[0], int.class);
        System.out.println(choice.invoke(value, 13));
        for (Method m : type.getDeclaredMethods()) {
            if (m.getName().equals(args[1])) System.out.println(m.invoke(value, 71));
        }
JAVA
        fi
        echo '    }'
        echo '}'
    } >"$work/NamedInvoke.java"
    javac --release 8 -Xlint:-options -d "$work/classes" "$work/Methods.java" "$work/NamedInvoke.java"
    jar cfe "$work/app.jar" NamedInvoke -C "$work/classes" .
    for java in "$@"; do
        release=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
        "$java" -jar "$work/app.jar" extra73 extra258 >"$work/reference"
        "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run "$work/app.wasm" -- extra73 extra258 >"$work/result"
        diff -u "$work/reference" "$work/result"
        echo "PASS $mode Java $release $(wc -c <"$work/app.wasm") bytes"
    done
done
