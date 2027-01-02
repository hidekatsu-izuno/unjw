#!/usr/bin/env bash
# Compare build-compatible deployment validation against Weld SE.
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
import probe.ServletCdiValidationProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiValidationProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiValidationProbe.java
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
service="$classes/META-INF/services/jakarta.enterprise.inject.build.compatible.spi.BuildCompatibleExtension"
classpath="$work/ref:$classes:$tomcat:$weld"
check_messages() {
    local log=$1 message
    shift
    for message in "$@"; do
        if ! grep -Fq "$message" "$log"; then
            echo "Missing $message from $log" >&2
            cat "$log" >&2
            exit 1
        fi
    done
}
for scenario in Lifecycle ValidationOnly Rejected DiscoveryError; do
    echo "probe.ServletCdiValidationProbe\$$scenario" >"$service"
    case "$scenario" in
        Lifecycle) expected=(validation-middle validation-finish) ;;
        ValidationOnly) expected=(validation-only) ;;
        Rejected) expected=(validation-first-error validation-exception validation-second-error) ;;
        # Reporting a discovery error still lets later callbacks run.
        DiscoveryError) expected=(validation-discovery-error validation-after-discovery-error) ;;
    esac
    reference_failed=0
    java -cp "$classpath" Reference >"$work/reference" 2>"$work/weld.log" || reference_failed=1
    check_messages "$work/weld.log" "${expected[@]}"
    case "$scenario" in
        Lifecycle|ValidationOnly)
            [[ $reference_failed == 0 && $(grep -Fxc validation-ok "$work/reference") == 2 ]] ;;
        *) [[ $reference_failed == 1 ]] ;;
    esac

    jar cf "$work/$scenario.war" -C "$work/app" .
    wasm="$work/$scenario.wasm"
    failed=0
    "$cli" wasm "$work/$scenario.war" -o "$wasm" 2>"$work/compiler.log" || failed=1
    if [[ $failed != "$reference_failed" ]]; then
        echo "Unexpected compilation result for $scenario" >&2
        cat "$work/compiler.log" >&2
        exit 1
    fi
    check_messages "$work/compiler.log" "${expected[@]}"
    if [[ $failed == 0 ]]; then
        python3 tests/fixtures/serve_injection.py "$cli" "$wasm" >"$work/actual"
        diff -u "$work/reference" "$work/actual"
    elif [[ -e "$wasm" ]]; then
        echo "Compiler emitted Wasm for a rejected deployment ($scenario)" >&2
        exit 1
    fi
    echo "PASS CDI validation ($scenario)"
done
