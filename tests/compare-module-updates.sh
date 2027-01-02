#!/usr/bin/env bash
# Run the same named-module graph with and without dynamic grants.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/src/app/main" "$work/src/lib/api" "$work/src/lib/internal"
echo 'module app { requires lib; }' >"$work/src/app/module-info.java"
echo 'module lib { exports api; provides api.Message with internal.Provider; }' >"$work/src/lib/module-info.java"
echo 'package api; public interface Message { String text(); }' >"$work/src/lib/api/Message.java"
echo 'package internal; public class Provider implements api.Message { public String text() { return "loaded"; } }' >"$work/src/lib/internal/Provider.java"
cat >"$work/src/lib/api/Control.java" <<'JAVA'
package api;
public class Control {
    static final Module SELF = Control.class.getModule();
    public static Module read(Module target) { return SELF.addReads(target); }
    public static Module exportTo(Module target) { return SELF.addExports("internal", target); }
    public static Module openTo(Module target) { return SELF.addOpens("internal", target); }
    public static Module missing(Module target) { return SELF.addExports("absent", target); }
    public static Class<?> type() { return internal.Target.class; }
}
JAVA
echo 'package internal; public class Target { private static int value = 42; }' >"$work/src/lib/internal/Target.java"
cp tests/fixtures/ModuleUpdatesProbe.java "$work/src/app/main/"
javac --release 11 --module-source-path "$work/src" -d "$work/classes" -m app,lib
echo "secret" > "$work/classes/lib/internal/payload.txt"
jar cf "$work/lib.jar" -C "$work/classes/lib" .
jar cfe "$work/app.jar" main.ModuleUpdatesProbe -C "$work/classes/app" .
"$java" --module-path "$work/lib.jar:$work/app.jar" -m app >"$work/expected"
"$cli" wasm --java-version "$release" --module-path "$work/lib.jar" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/app.hidden"
mv "$work/lib.jar" "$work/lib.hidden"
"$cli" run "$work/app.wasm" >"$work/actual" || { cat "$work/actual"; exit 1; }
diff -u "$work/expected" "$work/actual"
echo "PASS ModuleUpdatesProbe (Java $release)"
