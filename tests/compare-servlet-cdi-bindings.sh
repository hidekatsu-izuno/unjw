#!/usr/bin/env bash
# Compare CDI interceptor binding lookup across two requests against Weld SE.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/app/WEB-INF/classes"
mkdir -p "$classes/META-INF"
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;
import probe.ServletCdiBindingsProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiBindingsProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac -parameters --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiBindingsProbe.java
javac -parameters --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
cat >"$classes/META-INF/beans.xml" <<'XML'
<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated">
</beans>
XML
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
diff -u - "$work/reference" <<'EXPECTED'
base:7:1-a/override:11:2-b/default:7:1-c
base:7:1-a/override:11:2-b/default:7:1-c
EXPECTED
jar cf "$work/bindings.war" -C "$work/app" .
"$cli" wasm "$work/bindings.war" -o "$work/bindings.wasm"
python3 tests/fixtures/serve_injection.py "$cli" "$work/bindings.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS CDI interceptor binding lookup"
