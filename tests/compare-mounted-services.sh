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
    cat >"$work/ProviderStream.java" <<'JAVA'
import java.util.ServiceLoader;
class ProviderStream {
    static void check(ServiceLoader<Runnable> services) {
        ServiceLoader.Provider<Runnable> provider = services.stream().findFirst().get();
        System.out.println(provider.type().getName());
        System.out.println(provider == services.stream().findFirst().get());
        System.out.println(provider.get() != provider.get());
    }
}
JAVA
else
    echo 'class ProviderStream { static void check(java.util.ServiceLoader<Runnable> services) {} }' >"$work/ProviderStream.java"
fi
javac --release "$release" -Xlint:-options -d "$work/app" tests/fixtures/MountedServicesProbe.java "$work/ProviderStream.java"
mkdir -p "$work/app/META-INF/services"
echo 'MountedServicesProbe$ParentTask' >"$work/app/META-INF/services/java.lang.Runnable"
jar cfe "$work/app.jar" MountedServicesProbe -C "$work/app" .
"$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
mkdir -p "$work/plugins" "$work/provider/META-INF/services"
cat >"$work/Task.java" <<'JAVA'
package plugin;
public class Task implements Runnable {
    static { System.out.println("initialized"); }
    public Task() { System.out.println("constructed"); }
    public void run() { System.out.println("running"); }
}
JAVA
echo 'package plugin; public class Wrong {}' >"$work/Wrong.java"
cat >"$work/Retry.java" <<'JAVA'
package plugin;
public class Retry implements Runnable {
    private static int attempts;
    public Retry() {
        if (++attempts == 1) throw new IllegalStateException("first attempt");
    }
    public void run() { System.out.println("retried"); }
}
JAVA
javac --release 8 -Xlint:-options -d "$work/provider" "$work/Task.java" "$work/Wrong.java" "$work/Retry.java"
printf '# example\r\n  plugin.Task  # comment\nplugin.Task\n' >"$work/provider/META-INF/services/java.lang.Runnable"
jar cf "$work/plugins/provider.jar" -C "$work/provider" .
for root in syntax name providers repeat duplicate; do
    mkdir -p "$work/plugins/$root/META-INF/services"
done
printf 'plugin.Task\nMountedServicesProbe$ParentTask\n' >"$work/plugins/duplicate/META-INF/services/java.lang.Runnable"
printf '# discarded file\r\nplugin.Discarded\r\n  bad syntax # error\n' >"$work/plugins/syntax/META-INF/services/java.lang.Runnable"
printf '\n# comment\n9invalid.Name\n' >"$work/plugins/name/META-INF/services/java.lang.Runnable"
printf 'plugin.Discarded\nplugin.Missing\njava.lang.String\nplugin.Wrong\nplugin.Retry\nplugin.Retry\n' >"$work/plugins/providers/META-INF/services/java.lang.Runnable"
printf 'plugin.Task\nplugin.Missing\nplugin.Wrong\nplugin.Retry\n' >"$work/plugins/repeat/META-INF/services/java.lang.Runnable"
"$java" -jar "$work/app.jar" "file:$work/plugins/provider.jar" "file:$work/plugins/" >"$work/ref"
"$cli" run --allow-dir "$work/plugins::/plugins" "$work/app.wasm" -- file:/plugins/provider.jar file:/plugins/ >"$work/out" || { cat "$work/ref" "$work/out"; exit 1; }
diff -u "$work/ref" "$work/out"
echo "PASS MountedServicesProbe (Java $release)"
