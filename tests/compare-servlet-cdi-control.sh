#!/usr/bin/env bash
# Compare explicit activation at startup and servlet-owned contexts during HTTP requests.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
legacy="${UNJW_CDI2:-$repo/javax/enterprise/cdi-api/2.0.SP1/cdi-api-2.0.SP1.jar}"
legacy+=":$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
legacy+=":$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/Reference.java" <<'JAVA'
import jakarta.enterprise.context.control.RequestContextController;
import org.jboss.weld.environment.se.Weld;
import probe.ServletCdiControlProbe;

class Reference {
    public static void main(String[] args) {
        Weld weld = new Weld().disableDiscovery().addBeanClasses(
                ServletCdiControlProbe.class, ServletCdiControlProbe.Counter.class);
        try (var container = weld.initialize()) {
            var app = container.select(ServletCdiControlProbe.class).get();
            app.init();
            var request = container.select(RequestContextController.class).get();
            for (int i = 0; i < 2; i++) {
                if (!request.activate()) throw new AssertionError();
                try { System.out.println(app.result()); }
                finally { request.deactivate(); }
            }
        }
    }
}
JAVA
for ns in jakarta javax; do
    classes="$work/$ns/WEB-INF/classes"
    cp="$tomcat:$weld"
    if [[ $ns == javax ]]; then cp="$tomcat:$legacy:$weld"; fi
    sed "/^import jakarta.servlet/b; s/jakarta\./$ns./g" tests/fixtures/ServletCdiControlProbe.java >"$work/ServletCdiControlProbe.java"
    javac --release 17 -cp "$cp" -d "$classes" "$work/ServletCdiControlProbe.java"
    if [[ $ns == jakarta ]]; then
        javac --release 17 -cp "$classes:$cp" -d "$work/ref" "$work/Reference.java"
        java -cp "$work/ref:$classes:$cp" Reference >"$work/reference"
    fi
    jar cf "$work/control.war" -C "$work/$ns" .
    "$cli" wasm "$work/control.war" -o "$work/control.wasm"
    python3 tests/fixtures/serve_injection.py "$cli" "$work/control.wasm" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS $ns CDI request context controller"
done
