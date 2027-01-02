#!/usr/bin/env bash
# Compare BeanManager portable extensions against Weld SE.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/app/WEB-INF/classes"
services="$classes/META-INF/services"
mkdir -p "$services"
cat >"$services/jakarta.enterprise.inject.spi.Extension" <<'SERVICE'
# Portable CDI extension
probe.ServletCdiManagerExtensionProbe$Registered
probe.ServletCdiManagerExtensionProbe$Repeated
probe.ServletCdiManagerExtensionProbe$Repeated # second registration
SERVICE
cat >"$services/jakarta.enterprise.inject.build.compatible.spi.BuildCompatibleExtension" <<'SERVICE'
probe.Fallback
SERVICE
cat >"$work/Fallback.java" <<'JAVA'
package probe;
import jakarta.enterprise.inject.build.compatible.spi.*;

@SkipIfPortableExtensionPresent(ServletCdiManagerExtensionProbe.Registered.class)
public class Fallback implements BuildCompatibleExtension {
    @Discovery public void discover(Messages messages) {
        messages.error("unexpected fallback discovery");
    }
}
JAVA
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;
import probe.ServletCdiManagerExtensionProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiManagerExtensionProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiManagerExtensionProbe.java "$work/Fallback.java"
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
diff -u - "$work/reference" <<'EXPECTED'
extension exact singleton 1
extension exact singleton 2
EXPECTED
legacy="${UNJW_CDI2:-$repo/javax/enterprise/cdi-api/2.0.SP1/cdi-api-2.0.SP1.jar}"
legacy+=":$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
for namespace in jakarta javax; do
    if [[ $namespace == javax ]]; then
        mv "$services/jakarta.enterprise.inject.spi.Extension" "$services/javax.enterprise.inject.spi.Extension"
        sed -e 's/jakarta.enterprise/javax.enterprise/g' -e 's/jakarta.inject/javax.inject/g' \
            tests/fixtures/ServletCdiManagerExtensionProbe.java >"$work/ServletCdiManagerExtensionProbe.java"
        javac --release 17 -cp "$tomcat:$legacy" -d "$classes" "$work/ServletCdiManagerExtensionProbe.java"
    fi
    jar cf "$work/manager-extension.war" -C "$work/app" .
    "$cli" wasm "$work/manager-extension.war" -o "$work/manager-extension.wasm" 2>"$work/compiler.log" || {
        cat "$work/compiler.log" >&2
        exit 1
    }
    UNJW_STARTUP_TIMEOUT=${UNJW_STARTUP_TIMEOUT:-600} UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-600} \
    python3 tests/fixtures/serve_injection.py "$cli" "$work/manager-extension.wasm" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS $namespace CDI manager portable extensions"
done

# The build-compatible fallback must execute when the portable provider is absent.
mv "$services/javax.enterprise.inject.spi.Extension" "$work/portable-service"
jar cf "$work/fallback.war" -C "$work/app" .
if "$cli" wasm "$work/fallback.war" -o "$work/fallback.wasm" 2>"$work/fallback.log"; then
    echo "Expected fallback discovery to report its error" >&2
    exit 1
fi
grep -Fq "unexpected fallback discovery" "$work/fallback.log" || {
    cat "$work/fallback.log" >&2
    exit 1
}
echo "PASS CDI build-compatible fallback without portable extension"
