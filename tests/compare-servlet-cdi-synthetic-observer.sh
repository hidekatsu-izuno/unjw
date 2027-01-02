#!/usr/bin/env bash
# Compare build-compatible synthetic observer delivery against Weld SE.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/app/WEB-INF/classes"
mkdir -p "$classes/META-INF/services"
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;
import probe.ServletCdiSyntheticObserverProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiSyntheticObserverProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiSyntheticObserverProbe.java
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
printf '%s\n' 'probe.ServletCdiSyntheticObserverProbe$Extension' >"$classes/META-INF/services/jakarta.enterprise.inject.build.compatible.spi.BuildCompatibleExtension"
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
diff -u - "$work/reference" <<'EXPECTED'
ABC/AC/ABC/D/D/marked/any/marked/any/constructor0/configure1
ABC/AC/ABC/D/D/marked/any/marked/any/constructor0/configure1
EXPECTED
jar cf "$work/observer.war" -C "$work/app" .
"$cli" wasm "$work/observer.war" -o "$work/observer.wasm" 2>"$work/compiler.log" || {
    cat "$work/compiler.log" >&2
    exit 1
}
UNJW_STARTUP_TIMEOUT=${UNJW_STARTUP_TIMEOUT:-600} UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-600} \
python3 tests/fixtures/serve_injection.py "$cli" "$work/observer.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS CDI synthetic observer delivery"
