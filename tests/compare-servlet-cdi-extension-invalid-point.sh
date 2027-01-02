#!/usr/bin/env bash
# Reject unresolved points on a bean that the application never instantiates.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
legacy="${UNJW_CDI2:-$repo/javax/enterprise/cdi-api/2.0.SP1/cdi-api-2.0.SP1.jar}"
legacy+=":$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=ServletCdiExtensionLatePointProbe
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            throw new AssertionError("deployment succeeded");
        }
    }
}
JAVA
javac --release 17 -cp "$weld" -d "$work/ref" "$work/Reference.java"

for failure in unsatisfied ambiguous; do
    case $failure in
        unsatisfied)
            # Leave the original @Missing site unchanged.
            edit='/void lazy(/,/^        }/ { /event.configureInjectionPoint()/d; }'
            diagnostic='WELD-001408'
            ;;
        ambiguous)
            # Remove @Missing but leave both default implementations eligible.
            edit='/void lazy(/,/^        }/ s/\.type(First.class)//'
            diagnostic='WELD-001409'
            ;;
    esac
    sed "$edit" "tests/fixtures/$probe.java" >"$work/$probe.java"
    classes="$work/$failure/WEB-INF/classes"
    services="$classes/META-INF/services"
    mkdir -p "$services"
    echo "probe.$probe\$Registered" >"$services/jakarta.enterprise.inject.spi.Extension"
    printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
    javac --release 17 -cp "$tomcat:$weld" -d "$classes" "$work/$probe.java"
    if java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/weld.log" 2>&1 ||
            ! grep -q "$diagnostic" "$work/weld.log" ||
            ! grep -q 'Unused.missing' "$work/weld.log" ||
            grep -q 'unexpected construction' "$work/weld.log"; then
        cat "$work/weld.log" >&2
        exit 1
    fi
    echo "PASS Weld $failure injection point"
    for namespace in jakarta javax; do
        if [[ $namespace == javax ]]; then
            mv "$services/jakarta.enterprise.inject.spi.Extension" "$services/javax.enterprise.inject.spi.Extension"
            sed -i -e 's/jakarta.enterprise/javax.enterprise/g' -e 's/jakarta.inject/javax.inject/g' "$work/$probe.java"
            javac --release 17 -cp "$tomcat:$legacy" -d "$classes" "$work/$probe.java"
        fi
        artifact="$work/$namespace-$failure"
        jar cf "$artifact.war" -C "$work/$failure" .
        "$cli" wasm "$artifact.war" -o "$artifact.wasm"
        python3 - "$cli" "$artifact.wasm" "$failure" <<'PY'
import os, subprocess, sys

result = subprocess.run([sys.argv[1], "run", "--listen", "127.0.0.1:0", sys.argv[2]],
                        stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                        timeout=float(os.environ.get("UNJW_STARTUP_TIMEOUT", "600")))
output = result.stdout
reason = sys.argv[3].capitalize().encode() + b" dependencies for injection point"
if (result.returncode <= 0 or b"Serving HTTP on " in output or b"unexpected construction" in output
        or b"DeploymentException" not in output or reason not in output):
    raise RuntimeError(f"{sys.argv[2]} did not reject deployment as expected: {output[-5000:]}")
PY
        echo "PASS $namespace CDI $failure injection point"
    done
done
