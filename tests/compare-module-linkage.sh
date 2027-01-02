#!/usr/bin/env bash
# Compile with access for javac only. The Java and Wasm launches start without it.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/src/app"/{main,privatepkg} "$work/src/lib"/{api,internal,hidden}
echo 'module app { requires lib; exports main; }' >"$work/src/app/module-info.java"
echo 'module lib { exports api; }' >"$work/src/lib/module-info.java"
cat >"$work/src/lib/api/Control.java" <<'JAVA'
package api;
public class Control {
    public static int initialized;
    public static void exportTo(Module target) { Control.class.getModule().addExports("internal", target); }
    public static void openTo(Module target) { Control.class.getModule().addOpens("hidden", target); }
    public static void read(Module target) { Control.class.getModule().addReads(target); }
    public static int back() { return main.ModuleLinkageProbe.answer(); }
    public static Object instance() { return new internal.Item(); }
}
JAVA
cat >"$work/src/lib/api/Reader.java" <<'JAVA'
package api;
public class Reader {
    public static void call() {
        try { System.out.println(main.ModuleLinkageProbe.answer()); }
        catch (IllegalAccessError error) { System.out.println(error.getMessage()); }
    }
}
JAVA
echo 'package privatepkg; public class Answer { public static int value() { return 73; } }' >"$work/src/app/privatepkg/Answer.java"
for type in BeforeRead BeforeExport AfterExport; do
    cat >"$work/src/lib/api/$type.java" <<JAVA
package api;
public class $type {
    public static void call() {
        try { System.out.println(privatepkg.Answer.value()); }
        catch (IllegalAccessError error) { System.out.println(error.getMessage()); }
    }
}
JAVA
done
cat >"$work/src/lib/hidden/Secret.java" <<'JAVA'
package hidden;
public class Secret {
    public static int number = 17;
    public static Object make(java.lang.invoke.MethodHandles.Lookup lookup, String name, Class<?> type) {
        System.out.println(name + "=" + type.getName());
        return new internal.Item();
    }
}
JAVA
cat >"$work/src/lib/internal/Item.java" <<'JAVA'
package internal;
public class Item implements Operation {
    static { api.Control.initialized++; }
    public static int shared = 21;
    public int value = 3;
    public int get() { return value; }
    public static int sum(int a, int b) { return a + b; }
}
JAVA
echo 'package internal; public interface Operation { int get(); }' >"$work/src/lib/internal/Operation.java"
cp tests/fixtures/ModuleLinkageProbe.java "$work/src/app/main/"
for type in EarlyHandle LaterHandle SignatureOnly; do
    cat >"$work/src/app/main/$type.java" <<JAVA
package main;
import java.lang.invoke.MethodHandle;
class $type {
    static native MethodHandle sum();
    static native MethodHandle field();
    static native Class<?> type();
    static native java.lang.invoke.MethodType signature();
    static native java.lang.invoke.MethodType mixed();
    static native String dynamic();
    static native Object made();
}
JAVA
done
javac --release 11 --module-source-path "$work/src" --add-exports lib/internal=app \
    --add-exports lib/hidden=app --add-reads lib=app --add-exports app/privatepkg=lib -d "$work/classes" -m app,lib
java tests/fixtures/ModuleHandleConstants.java "$work/classes/app/main"
jar cf "$work/lib.jar" -C "$work/classes/lib" .
jar cfe "$work/app.jar" main.ModuleLinkageProbe -C "$work/classes/app" .
"$java" --module-path "$work/lib.jar:$work/app.jar" -m app >"$work/expected"
"$cli" wasm --java-version "$release" --module-path "$work/lib.jar" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/app.hidden"
mv "$work/lib.jar" "$work/lib.hidden"
"$cli" run "$work/app.wasm" >"$work/actual" || { cat "$work/actual"; exit 1; }
diff -u "$work/expected" "$work/actual"
echo "PASS ModuleLinkageProbe (Java $release)"
