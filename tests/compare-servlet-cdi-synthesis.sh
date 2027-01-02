#!/usr/bin/env bash
# Compare build-compatible bean synthesis against Weld SE.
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
import probe.ServletCdiSynthesisProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiSynthesisProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiSynthesisProbe.java
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
printf '%s\n' 'probe.ServletCdiSynthesisProbe$Extension' >"$classes/META-INF/services/jakarta.enterprise.inject.build.compatible.spi.BuildCompatibleExtension"
check_callbacks() {
    local log=$1 callback
    for callback in ordinary defined registered validated; do
        if [[ $(grep -Fc "synthesis-$callback" "$log") != 1 ]]; then
            cat "$log" >&2
            echo "Expected one synthesis callback for $callback" >&2
            exit 1
        fi
    done
}
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
check_callbacks "$work/weld.log"
diff -u - "$work/reference" <<'EXPECTED'
plain/text-fallback/1
plain/text-fallback/2
EXPECTED
jar cf "$work/synthesis.war" -C "$work/app" .
"$cli" wasm "$work/synthesis.war" -o "$work/synthesis.wasm" 2>"$work/compiler.log" || {
    cat "$work/compiler.log" >&2
    exit 1
}
check_callbacks "$work/compiler.log"
# Weld 6.0.3 reports false for isSynthetic() even though all three ordinary
# bean kinds are false. Verify the synthetic flag separately for unjw.
grep -Fq synthesis-synthetic "$work/compiler.log"
python3 tests/fixtures/serve_injection.py "$cli" "$work/synthesis.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS CDI bean synthesis"
