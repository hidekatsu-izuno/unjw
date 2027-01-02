#!/usr/bin/env bash
# A service module and a provider installed only after compilation.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work"/{src/{consumer,provider},lib,plugins,extra/META-INF/services}
echo 'module consumer { uses java.lang.Runnable; }' >"$work/src/consumer/module-info.java"
echo 'module provider { provides java.lang.Runnable with impl.First, impl.Factory; }' >"$work/src/provider/module-info.java"
cp tests/fixtures/MixedServicesProbe.java "$work/src/consumer/"
cat >"$work/src/provider/First.java" <<'JAVA'
package impl;
public class First implements Runnable {
    public void run() { System.out.println("first"); }
}
JAVA
cat >"$work/src/provider/Factory.java" <<'JAVA'
package impl;
public class Factory {
    public static Second provider() { return new Second(); }
    public static class Second implements Runnable {
        public void run() { System.out.println("factory"); }
    }
}
JAVA
javac --release 11 --module-source-path "$work/src" -d "$work/out" "$work"/src/*/*.java
jar cfe "$work/app.jar" probe.MixedServicesProbe -C "$work/out/consumer" .
jar cf "$work/lib/provider.jar" -C "$work/out/provider" .
"$cli" wasm --java-version "$release" --module-path "$work/lib" "$work/app.jar" -o "$work/app.wasm"
echo 'package extra; public class Task implements Runnable { public void run() { System.out.println("extra"); } }' >"$work/Task.java"
javac --release 11 -d "$work/extra" "$work/Task.java"
printf 'extra.Task\n' >"$work/extra/META-INF/services/java.lang.Runnable"
jar cf "$work/plugins/task.jar" -C "$work/extra" .
"$java" --module-path "$work/lib:$work/app.jar" -m consumer "file:$work/plugins/task.jar" >"$work/ref"
"$cli" run --allow-dir "$work/plugins::/plugins" "$work/app.wasm" -- file:/plugins/task.jar >"$work/actual" || { cat "$work/ref" "$work/actual"; exit 1; }
diff -u "$work/ref" "$work/actual"
echo "PASS MixedServicesProbe (Java $release)"
