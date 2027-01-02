#!/usr/bin/env bash
# Compare build-compatible bean registration against Weld SE.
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
import probe.ServletCdiRegistrationProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiRegistrationProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiRegistrationProbe.java
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
printf '%s\n' 'probe.ServletCdiRegistrationProbe$Extension' >"$classes/META-INF/services/jakarta.enterprise.inject.build.compatible.spi.BuildCompatibleExtension"
check_callbacks() {
    local log=$1 callback
    for callback in class field method complete; do
        if [[ $(grep -Fc "registration-$callback" "$log") != 1 ]]; then
            cat "$log" >&2
            echo "Expected one registration callback for $callback" >&2
            exit 1
        fi
    done
}
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
check_callbacks "$work/weld.log"
if [[ $(grep -Fxc 'class/field/method' "$work/reference") != 2 ]]; then
    cat "$work/reference" >&2
    exit 1
fi
jar cf "$work/registration.war" -C "$work/app" .
"$cli" wasm "$work/registration.war" -o "$work/registration.wasm" 2>"$work/compiler.log" || {
    cat "$work/compiler.log" >&2
    exit 1
}
check_callbacks "$work/compiler.log"
python3 tests/fixtures/serve_injection.py "$cli" "$work/registration.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
# An extension with registration alone can reject the deployment.
printf '%s\n' 'probe.ServletCdiRegistrationProbe$Rejected' >"$classes/META-INF/services/jakarta.enterprise.inject.build.compatible.spi.BuildCompatibleExtension"
if java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/rejected.log"; then
    echo "Weld accepted rejected registration" >&2
    exit 1
fi
jar cf "$work/rejected.war" -C "$work/app" .
if "$cli" wasm "$work/rejected.war" -o "$work/rejected.wasm" 2>"$work/rejected-cli.log"; then
    echo "unjw accepted rejected registration" >&2
    exit 1
fi
for log in "$work/rejected.log" "$work/rejected-cli.log"; do
    grep -Fq registration-rejected "$log" || { cat "$log" >&2; exit 1; }
done
test ! -e "$work/rejected.wasm"
echo "PASS CDI bean registration and rejection"
