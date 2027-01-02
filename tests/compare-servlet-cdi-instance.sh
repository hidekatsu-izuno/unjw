#!/usr/bin/env bash
# Compare a servlet with Weld SE. Also exercise legacy CDI on a Jakarta servlet container.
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
import org.jboss.weld.environment.se.Weld;
import probe.ServletCdiInstanceProbe;

class Reference {
    public static void main(String[] args) {
        Weld weld = new Weld().disableDiscovery().addBeanClasses(ServletCdiInstanceProbe.class,
            ServletCdiInstanceProbe.First.class, ServletCdiInstanceProbe.Second.class, ServletCdiInstanceProbe.Third.class);
        try (var context = weld.initialize()) {
            var app = context.select(ServletCdiInstanceProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
for namespace in jakarta javax; do
    classes="$work/$namespace/WEB-INF/classes"
    cp="$tomcat:$weld"
    if [[ $namespace == javax ]]; then cp="$tomcat:$legacy:$weld"; fi
    sed "/^import jakarta.servlet/b; /^import jakarta.annotation.Priority/b; s/jakarta\./$namespace./g" tests/fixtures/ServletCdiInstanceProbe.java >"$work/ServletCdiInstanceProbe.java"
    if [[ $namespace == javax ]]; then
        sed -i '/BEGIN CDI 4/,/END CDI 4/d' "$work/ServletCdiInstanceProbe.java"
    fi
    javac --release 17 -cp "$cp" -d "$classes" "$work/ServletCdiInstanceProbe.java"
    if [[ $namespace == jakarta ]]; then
        javac --release 17 -cp "$classes:$cp" -d "$work/ref" "$work/Reference.java"
        java -cp "$work/ref:$classes:$cp" Reference >"$work/reference"
    fi
    jar cf "$work/instance.war" -C "$work/$namespace" .
    "$cli" wasm "$work/instance.war" -o "$work/instance.wasm"
    # Debug builds can compile the service and lazy stream adapters on first use.
    UNJW_STARTUP_TIMEOUT=${UNJW_STARTUP_TIMEOUT:-240} \
    UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-300} \
        python3 tests/fixtures/serve_injection.py "$cli" "$work/instance.wasm" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS $namespace CDI instance"
done
