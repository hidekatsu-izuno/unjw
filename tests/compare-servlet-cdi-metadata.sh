#!/usr/bin/env bash
# Instance.Handle is available from CDI 4. Keep Weld outside the application archive.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/app/WEB-INF/classes"
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;
import probe.ServletCdiMetadataProbe;
import probe.ServletCdiMetadataProbe.*;

class Reference {
    public static void main(String[] args) {
        Weld weld = new Weld().disableDiscovery().addBeanClasses(
                ServletCdiMetadataProbe.class, Primary.class, Other.class, Maker.class);
        try (var context = weld.initialize()) {
            var app = context.select(ServletCdiMetadataProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiMetadataProbe.java
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference"
jar cf "$work/metadata.war" -C "$work/app" .
"$cli" wasm "$work/metadata.war" -o "$work/metadata.wasm"
python3 tests/fixtures/serve_injection.py "$cli" "$work/metadata.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS CDI bean metadata"
