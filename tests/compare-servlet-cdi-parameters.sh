#!/usr/bin/env bash
# Compare constructor and initializer parameter enhancements with Weld SE.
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
import probe.ServletCdiParametersProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiParametersProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
src=tests/fixtures/ServletCdiParametersProbe.java
javac --release 17 -parameters -cp "$tomcat:$weld" -d "$classes" "$src"
javac --release 17 -cp "$tomcat:$weld" -d "$work/plain" "$src"
cp "$work/plain/probe/ServletCdiParametersProbe\$Unnamed.class" "$classes/probe/"
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
printf '%s\n' 'probe.ServletCdiParametersProbe$Extension' >"$classes/META-INF/services/jakarta.enterprise.inject.build.compatible.spi.BuildCompatibleExtension"
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference"
if [[ $(grep -Fxc 'ctor=AB init=BA single=D unnamed=DB' "$work/reference") != 2 ]]; then
    cat "$work/reference" >&2
    exit 1
fi
jar cf "$work/parameters.war" -C "$work/app" .
"$cli" wasm "$work/parameters.war" -o "$work/parameters.wasm"
python3 tests/fixtures/serve_injection.py "$cli" "$work/parameters.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS CDI parameter enhancement"
