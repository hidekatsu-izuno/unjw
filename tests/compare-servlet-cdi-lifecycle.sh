#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/web/WEB-INF/classes"
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;
import probe.ServletCdiLifecycleProbe;
class Reference {
    public static void main(String[] args) {
        Weld weld = new Weld().disableDiscovery().addBeanClasses(ServletCdiLifecycleProbe.class,
                ServletCdiLifecycleProbe.Hidden.class, ServletCdiLifecycleProbe.Replaced.class);
        try (var container = weld.initialize()) {
            var probe = container.select(ServletCdiLifecycleProbe.class).get();
            System.out.println(probe.exercise());
            System.out.println(probe.exercise());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiLifecycleProbe.java
javac --release 17 -cp "$tomcat:$weld:$classes" -d "$work/ref" "$work/Reference.java"
java -cp "$tomcat:$weld:$classes:$work/ref" Reference >"$work/expected"
jar cf "$work/app.war" -C "$work/web" .
"$cli" wasm "$work/app.war" -o "$work/app.wasm"
python3 tests/fixtures/serve_injection.py "$cli" "$work/app.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo 'PASS CDI inherited, overridden and private lifecycle callbacks'
