#!/usr/bin/env bash
# Compare XML alternative selection against Weld SE.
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
import probe.ServletCdiXmlAlternativesProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiXmlAlternativesProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiXmlAlternativesProbe.java
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
cat >"$classes/META-INF/beans.xml" <<'XML'
<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated">
    <alternatives>
        <class>probe.ServletCdiXmlAlternativesProbe$Selected</class>
        <class>probe.ServletCdiXmlAlternativesProbe$Unranked</class>
        <stereotype>probe.ServletCdiXmlAlternativesProbe$Preferred</stereotype>
    </alternatives>
</beans>
XML
lib="$work/app/WEB-INF/lib/library.jar"
mkdir -p "$work/library/probe" "$work/library/META-INF" "$work/app/WEB-INF/lib"
mv "$classes/probe/ServletCdiXmlAlternativesProbe\$Library.class" "$work/library/probe/"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$work/library/META-INF/beans.xml"
jar cf "$lib" -C "$work/library" .
java -cp "$work/ref:$classes:$lib:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
diff -u - "$work/reference" <<'EXPECTED'
class stereotype producer disabled isolated
class stereotype producer disabled isolated
EXPECTED
jar cf "$work/xml-alternatives.war" -C "$work/app" .
"$cli" wasm --cdi-xml-alternatives "$work/xml-alternatives.war" -o "$work/xml-alternatives.wasm" 2>"$work/compiler.log" || {
    cat "$work/compiler.log" >&2
    exit 1
}
UNJW_STARTUP_TIMEOUT=${UNJW_STARTUP_TIMEOUT:-600} UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-600} \
python3 tests/fixtures/serve_injection.py "$cli" "$work/xml-alternatives.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS CDI XML alternative selection"
