#!/usr/bin/env bash
# Compare metadata serialization against Weld SE.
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
import probe.ServletCdiMetadataSerializationProbe;

class Reference {
    public static void main(String[] args) throws Exception {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiMetadataSerializationProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiMetadataSerializationProbe.java
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
diff -u - "$work/reference" <<'EXPECTED'
metadata serialization 1
metadata serialization 2
EXPECTED
legacy="${UNJW_CDI2:-$repo/javax/enterprise/cdi-api/2.0.SP1/cdi-api-2.0.SP1.jar}"
legacy+=":$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
legacy+=":$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
for namespace in jakarta javax; do
    if [[ $namespace == javax ]]; then
        sed -e 's/jakarta.enterprise.inject.spi.BeanContainer/BeanManager/g' \
            -e 's/jakarta.annotation/javax.annotation/g' -e 's/jakarta.enterprise/javax.enterprise/g' -e 's/jakarta.inject/javax.inject/g' \
            tests/fixtures/ServletCdiMetadataSerializationProbe.java >"$work/ServletCdiMetadataSerializationProbe.java"
        javac --release 17 -cp "$tomcat:$legacy" -d "$classes" "$work/ServletCdiMetadataSerializationProbe.java"
    fi
    jar cf "$work/metadata-serialization.war" -C "$work/app" .
    "$cli" wasm "$work/metadata-serialization.war" -o "$work/metadata-serialization.wasm" 2>"$work/compiler.log" || {
        cat "$work/compiler.log" >&2
        exit 1
    }
    UNJW_STARTUP_TIMEOUT=${UNJW_STARTUP_TIMEOUT:-600} UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-600} \
    python3 tests/fixtures/serve_injection.py "$cli" "$work/metadata-serialization.wasm" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS $namespace CDI portable metadata serialization"
done

# The alternative exists only in this archive's enabled view. Resolving
# the serialized ID against the default manager would lose the declaration.
sed 's/@Named("managed")/@jakarta.enterprise.inject.Alternative @Named("managed")/' \
    tests/fixtures/ServletCdiMetadataSerializationProbe.java >"$work/ServletCdiMetadataSerializationProbe.java"
javac --release 17 -cp "$tomcat:$weld" -d "$classes" "$work/ServletCdiMetadataSerializationProbe.java"
cat >"$classes/META-INF/beans.xml" <<'XML'
<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated">
    <alternatives>
        <class>probe.ServletCdiMetadataSerializationProbe$Managed</class>
    </alternatives>
</beans>
XML
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/xml-reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
jar cf "$work/xml.war" -C "$work/app" .
"$cli" wasm --cdi-xml-alternatives "$work/xml.war" -o "$work/xml.wasm"
UNJW_STARTUP_TIMEOUT=${UNJW_STARTUP_TIMEOUT:-600} UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-600} \
    python3 tests/fixtures/serve_injection.py "$cli" "$work/xml.wasm" >"$work/actual"
diff -u "$work/xml-reference" "$work/actual"
echo "PASS CDI archive-specific metadata serialization"
