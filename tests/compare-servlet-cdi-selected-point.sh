#!/usr/bin/env bash
# Compare selected injection point against Weld SE.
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
import probe.ServletCdiSelectedPointProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiSelectedPointProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiSelectedPointProbe.java
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
diff -u - "$work/reference" <<'EXPECTED'
selected injection point 1
selected injection point 2
EXPECTED
legacy="${UNJW_CDI2:-$repo/javax/enterprise/cdi-api/2.0.SP1/cdi-api-2.0.SP1.jar}"
legacy+=":$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
legacy+=":$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
for namespace in jakarta javax; do
    if [[ $namespace == javax ]]; then
        sed -e '/BEGIN CDI 4/,/END CDI 4/d' -e 's/jakarta.annotation/javax.annotation/g' -e 's/jakarta.enterprise/javax.enterprise/g' -e 's/jakarta.inject/javax.inject/g' \
            tests/fixtures/ServletCdiSelectedPointProbe.java >"$work/ServletCdiSelectedPointProbe.java"
        javac --release 17 -cp "$tomcat:$legacy" -d "$classes" "$work/ServletCdiSelectedPointProbe.java"
    fi
    jar cf "$work/selected-point.war" -C "$work/app" .
    "$cli" wasm "$work/selected-point.war" -o "$work/selected-point.wasm" 2>"$work/compiler.log" || {
        cat "$work/compiler.log" >&2
        exit 1
    }
    UNJW_STARTUP_TIMEOUT=${UNJW_STARTUP_TIMEOUT:-600} UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-600} \
    python3 tests/fixtures/serve_injection.py "$cli" "$work/selected-point.wasm" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS $namespace CDI portable selected injection point"
done
