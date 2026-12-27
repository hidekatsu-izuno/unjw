#!/usr/bin/env bash
# Dynamic method names force reflection to resolve the module graph at run time.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/ModuleWalk.java" <<'EOF'
import java.lang.reflect.Method;
import java.util.Collection;
import java.util.Set;

public class ModuleWalk {
    static Object invoke(Object receiver, String name) throws Exception {
        Method method = receiver.getClass().getMethod(name);
        return method.invoke(receiver);
    }
    public static void main(String[] args) throws Exception {
        for (int pass = 0; pass < 2; pass++) {
            Object module = invoke(Object.class, args[0]);
            Object layer = invoke(module, args[1]);
            System.out.println(((Collection<?>) invoke(layer, args[2])).size());
            Object config = invoke(layer, args[3]);
            Set<?> modules = (Set<?>) invoke(config, args[4]);
            boolean found = false;
            for (Object resolved : modules) {
                if ("java.base".equals(invoke(resolved, args[5]))) {
                    System.out.println(invoke(resolved, args[3]) == config);
                    System.out.println(((Set<?>) invoke(resolved, args[6])).isEmpty());
                    System.out.println(invoke(resolved, args[7]) != null);
                    found = true;
                    break;
                }
            }
            if (!found) throw new AssertionError("java.base");
            Method parents = layer.getClass().getMethod(args[2]);
            try { parents.invoke(module); throw new AssertionError(); }
            catch (IllegalArgumentException expected) { System.out.println("receiver"); }
            try { parents.invoke(layer, 1); throw new AssertionError(); }
            catch (IllegalArgumentException expected) { System.out.println("arity"); }
        }
    }
}
EOF
cat >"$work/Start.java" <<'EOF'
import jakarta.servlet.ServletContextEvent;
import jakarta.servlet.ServletContextListener;
import jakarta.servlet.annotation.WebListener;

@WebListener
public final class Start implements ServletContextListener {
    public void contextInitialized(ServletContextEvent event) {
        try {
            ModuleWalk.main(System.getProperty("probe.walk").split(","));
            System.out.println("module walk done");
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }
}
EOF
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
mkdir -p "$work/app/WEB-INF/classes"
javac --release 11 -d "$work" "$work/ModuleWalk.java"
javac --release 17 -cp "$work:$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/*" \
    -d "$work/app/WEB-INF/classes" "$work/Start.java"
cp "$work/ModuleWalk.class" "$work/app/WEB-INF/classes/"
jar cf "$work/walk.war" -C "$work/app" .
jar cfe "$work/walk.jar" ModuleWalk -C "$work" ModuleWalk.class
args=(getModule getLayer parents configuration modules name reads reference)
java -jar "$work/walk.jar" "${args[@]}" > "$work/expected"
for version in "${@:-25}"; do
    "$cli" wasm --java-version "$version" "$work/walk.war" -o "$work/walk.wasm"
    cache=()
    if [[ $(uname -s) == Linux ]]; then cache=(--aot-cache-dir "$work/cache-$version"); fi
    python3 - "$work" "$cli" run --allow-dir "" "${cache[@]}" --listen 127.0.0.1:0 \
        "-Dprobe.walk=$(IFS=,; echo "${args[*]}")" "$work/walk.wasm" <<'PYTHON'
import pathlib, subprocess, sys, time
work = pathlib.Path(sys.argv[1])
log = work / "server.log"
with log.open("wb") as output:
    server = subprocess.Popen(sys.argv[2:], stdout=output, stderr=subprocess.STDOUT)
    try:
        deadline = time.monotonic() + 900
        while server.poll() is None and time.monotonic() < deadline:
            text = log.read_text()
            if "Serving HTTP on " in text and "module walk done" in text:
                (work / "out").write_text(text.split("module walk done")[0])
                break
            time.sleep(0.25)
        else:
            raise AssertionError(log.read_text()[-3000:])
    finally:
        if server.poll() is None:
            server.terminate()
            try:
                server.wait(timeout=20)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()
                raise
PYTHON
    echo "$(wc -c < "$work/walk.wasm") Wasm bytes"
    if (( ${#cache[@]} )); then
        test -d "$work/cache-$version"
        find "$work/cache-$version" -name '*.cwasm' -printf '%s\n' |
            awk '{sum+=$1} END {print NR, "AOT entries,", sum, "bytes"; exit (NR != 1)}'
    fi
    diff -u "$work/expected" "$work/out"
    echo "PASS reflective module graph Java $version"
done
