#!/usr/bin/env bash
# Compare portable extension bean registration against Weld SE.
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
probe.ServletCdiBeanRegistrationProbe$Registered
SERVICE
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;
import probe.ServletCdiBeanRegistrationProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiBeanRegistrationProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiBeanRegistrationProbe.java
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
jar cf "$work/registration.war" -C "$work/app" .
"$cli" wasm "$work/registration.war" -o "$work/registration.wasm"
for mode in group second off rank2147483647 rank-2147483648; do
    java "-Dprobe.mode=$mode" -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
        cat "$work/weld.log" >&2
        exit 1
    }
    case $mode in
        group|rank2147483647) expected=$'group 1 2\ngroup 3 4' ;;
        second|rank-2147483648) expected=$'group 11 12\ngroup 13 14' ;;
        off) expected=$'group fallback fallback\ngroup fallback fallback' ;;
    esac
    diff -u <(printf '%s\n' "$expected") "$work/reference"
    UNJW_STARTUP_TIMEOUT=${UNJW_STARTUP_TIMEOUT:-600} UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-600} \
        python3 tests/fixtures/serve_injection.py "$cli" "$work/registration.wasm" "-Dprobe.mode=$mode" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS CDI AfterBeanDiscovery.addBean $mode"
done
