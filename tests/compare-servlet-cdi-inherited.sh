#!/usr/bin/env bash
# Compare inherited member enhancements with Weld SE.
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
import probe.ServletCdiInheritedProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiInheritedProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
src=tests/fixtures/ServletCdiInheritedProbe.java
javac --release 17 -cp "$tomcat:$weld" -d "$classes" "$src"
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
printf '%s\n' 'probe.ServletCdiInheritedProbe$Extension' >"$classes/META-INF/services/jakarta.enterprise.inject.build.compatible.spi.BuildCompatibleExtension"
check_callbacks() {
    local log=$1 callback
    for callback in parent-field child-field child-constructor private-init product-field producer disposer observer async post pre parent-override child-override; do
        if [[ $(grep -Fc "inherited-$callback" "$log") != 1 ]]; then
            cat "$log" >&2
            echo "Expected one callback for $callback" >&2
            exit 1
        fi
    done
}
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
check_callbacks "$work/weld.log"
if [[ $(grep -Fxc 'parent=0 child=7 sibling=0 destroyed=15 observed=11' "$work/reference") != 2 ]]; then
    cat "$work/reference" >&2
    exit 1
fi
jar cf "$work/inherited.war" -C "$work/app" .
"$cli" wasm "$work/inherited.war" -o "$work/inherited.wasm" 2>"$work/compiler.log" || {
    cat "$work/compiler.log" >&2
    exit 1
}
check_callbacks "$work/compiler.log"
python3 tests/fixtures/serve_injection.py "$cli" "$work/inherited.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS CDI inherited enhancement"
