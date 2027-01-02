#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if ((release >= 11)); then
    cat >"$work/Descriptors.java" <<'JAVA'
import java.util.*;
class Descriptors {
    static void check(ServiceLoader<Runnable> services) {
        Iterator<ServiceLoader.Provider<Runnable>> it = services.stream().iterator();
        while (true) {
            String stage = "descriptor";
            try {
                if (!it.hasNext()) return;
                ServiceLoader.Provider<Runnable> p = it.next();
                System.out.println(p.type().getName());
                stage = "get";
                p.get().run();
            } catch (ServiceConfigurationError error) {
                ServiceConstructorsProbe.report(stage, error);
            }
        }
    }
}
JAVA
else
    echo 'class Descriptors { static void check(java.util.ServiceLoader<Runnable> services) {} }' >"$work/Descriptors.java"
fi
javac --release "$release" -Xlint:-options -d "$work/app" tests/fixtures/ServiceConstructorsProbe.java "$work/Descriptors.java"
jar cfe "$work/app.jar" ServiceConstructorsProbe -C "$work/app" .
"$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
mkdir -p "$work/plugins" "$work/classes/META-INF/services"
for type in Missing Hidden Broken Valid; do
    case "$type" in
        Missing) ctor='public Missing(int n) {}';;
        Hidden) ctor='private Hidden() {}';;
        Broken) ctor='public Broken() { throw new IllegalArgumentException("from constructor"); }';;
        Valid) ctor='public Valid() {}';;
    esac
    echo "package plugin; public class $type implements Runnable {
        static { System.out.println(\"init $type\"); }
        $ctor
        public void run() { System.out.println(\"run $type\"); }
    }" >"$work/$type.java"
    echo "plugin.$type" >>"$work/classes/META-INF/services/java.lang.Runnable"
done
javac --release 8 -Xlint:-options -d "$work/classes" "$work"/{Missing,Hidden,Broken,Valid}.java
jar cf "$work/plugins/tasks.jar" -C "$work/classes" .
"$java" -jar "$work/app.jar" "file:$work/plugins/tasks.jar" >"$work/ref"
"$cli" run --allow-dir "$work/plugins::/plugins" "$work/app.wasm" -- file:/plugins/tasks.jar >"$work/out" || { cat "$work/ref" "$work/out"; exit 1; }
diff -u "$work/ref" "$work/out"
echo "PASS ServiceConstructorsProbe (Java $release, mounted)"
jar cfe "$work/linked.jar" ServiceConstructorsProbe -C "$work/app" . -C "$work/classes" .
"$java" -jar "$work/linked.jar" >"$work/ref"
"$cli" run --java-version "$release" "$work/linked.jar" >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS ServiceConstructorsProbe (Java $release, linked)"
