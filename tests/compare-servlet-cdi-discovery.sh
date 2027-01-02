#!/usr/bin/env bash
# Compare service discovery in a WAR with Weld SE.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/app/WEB-INF/classes"
lib="$work/app/WEB-INF/lib"
mkdir -p "$classes/META-INF/services" "$work/extra/META-INF" "$work/extra/probe" "$lib"
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;
import probe.ServletCdiDiscoveryProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var manager = context.getBeanManager();
            boolean registered = args[0].equals("registered");
            if (manager.isQualifier(ServletCdiDiscoveryProbe.Flavor.class) != registered
                    || manager.isStereotype(ServletCdiDiscoveryProbe.Feature.class) != registered
                    || manager.isInterceptorBinding(ServletCdiDiscoveryProbe.Traced.class) != registered)
                throw new AssertionError("unexpected metadata for " + args[0]);
            var app = context.select(ServletCdiDiscoveryProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiDiscoveryProbe.java
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
# Only Extra should become visible when the extension is registered.
mv "$classes/probe/ServletCdiDiscoveryProbe\$Extra.class" \
   "$classes/probe/ServletCdiDiscoveryProbe\$Unlisted.class" "$work/extra/probe/"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="none"/>' >"$work/extra/META-INF/beans.xml"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
jar cf "$lib/extra.jar" -C "$work/extra" .
service="$classes/META-INF/services/jakarta.enterprise.inject.build.compatible.spi.BuildCompatibleExtension"
classpath="$work/ref:$classes:$lib/extra.jar:$tomcat:$weld"
check_messages() {
    local log message
    for log in "$work/weld.log" "$work/compiler.log"; do
        for message in "$@"; do
            if ! grep -Fq "$message" "$log"; then
                echo "Missing $message in $log" >&2
                cat "$log" >&2
                exit 1
            fi
        done
    done
}
for scenario in absent registered; do
    expected_points=0
    if [[ $scenario == registered ]]; then
        expected_points=3
        printf '%s\n' '# Build-compatible extension' 'probe.ServletCdiDiscoveryProbe$Extension' >"$service"
    fi
    java -cp "$classpath" Reference "$scenario" >"$work/reference" 2>"$work/weld.log" || { cat "$work/weld.log" >&2; exit 1; }
    if [[ $(grep -Fc " points=$expected_points " "$work/reference") != 2 ]]; then
        echo "Unexpected Weld injection points ($scenario)" >&2
        cat "$work/reference" >&2
        exit 1
    fi
    jar cf "$work/discovery.war" -C "$work/app" .
    "$cli" wasm "$work/discovery.war" -o "$work/discovery.wasm" 2>"$work/compiler.log" || {
        cat "$work/compiler.log" >&2
        exit 1
    }
    if [[ $scenario == registered ]]; then
        check_messages discovery-info-情報 discovery-warning-警告 enhancement-counter \
            enhancement-field enhancement-skipped-field enhancement-method \
            enhancement-skipped-method enhancement-constructor inspected-class inspected-field inspected-method
    fi
    UNJW_STARTUP_TIMEOUT=${UNJW_STARTUP_TIMEOUT:-300} UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-300} \
        python3 tests/fixtures/serve_injection.py "$cli" "$work/discovery.wasm" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS CDI discovery ($scenario)"
done

# Messages.error must collect all problems before rejecting deployment.
printf '%s\n' 'probe.ServletCdiDiscoveryProbe$FailingExtension' >"$service"
if java -cp "$classpath" Reference failing 2>"$work/weld.log"; then
    echo "Weld accepted a failing extension" >&2
    exit 1
fi
jar cf "$work/failing.war" -C "$work/app" .
if "$cli" wasm "$work/failing.war" -o "$work/failing.wasm" 2>"$work/compiler.log"; then
    echo "Compiler accepted a failing extension" >&2
    exit 1
fi
if [[ -e "$work/failing.wasm" ]]; then
    echo "Compiler wrote Wasm for a rejected WAR" >&2
    exit 1
fi
check_messages discovery-first-error discovery-second-error discovery-exception
echo "PASS CDI discovery (reported errors)"
