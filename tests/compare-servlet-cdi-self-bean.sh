#!/usr/bin/env bash
# Compare self bean against Weld SE.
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
import probe.ServletCdiSelfBeanProbe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select(ServletCdiSelfBeanProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiSelfBeanProbe.java
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
diff -u - "$work/reference" <<'EXPECTED'
self bean 1
self bean 2
EXPECTED
legacy="${UNJW_CDI2:-$repo/javax/enterprise/cdi-api/2.0.SP1/cdi-api-2.0.SP1.jar}"
legacy+=":$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
legacy+=":$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
for namespace in jakarta javax; do
    if [[ $namespace == javax ]]; then
        sed -e 's/jakarta.annotation/javax.annotation/g' -e 's/jakarta.enterprise/javax.enterprise/g' -e 's/jakarta.inject/javax.inject/g' \
            tests/fixtures/ServletCdiSelfBeanProbe.java >"$work/ServletCdiSelfBeanProbe.java"
        javac --release 17 -cp "$tomcat:$legacy" -d "$classes" "$work/ServletCdiSelfBeanProbe.java"
    fi
    jar cf "$work/self-bean.war" -C "$work/app" .
    "$cli" wasm "$work/self-bean.war" -o "$work/self-bean.wasm" 2>"$work/compiler.log" || {
        cat "$work/compiler.log" >&2
        exit 1
    }
    UNJW_STARTUP_TIMEOUT=${UNJW_STARTUP_TIMEOUT:-600} UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-600} \
    python3 tests/fixtures/serve_injection.py "$cli" "$work/self-bean.wasm" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS $namespace CDI portable self bean"
done

# Keep invalid sites reachable from the servlet in both containers.
for failure in raw wildcard wrong producer; do
    expected=WELD-001453
    case "$failure" in
        raw) edit='s/@Inject Bean<Managed> field;/@Inject Bean field;/'; expected=WELD-001452 ;;
        wildcard) edit='s/@Inject Bean<Managed> field;/@Inject Bean<?> field;/' ;;
        wrong) edit='s/@Inject Bean<Managed> field;/@Inject Bean<Object> field;/' ;;
        producer) edit='s/make(Bean<Product> self) { return new Product(self); }/make(Bean<Factory> self) { return null; }/' ;;
    esac
    sed "$edit" tests/fixtures/ServletCdiSelfBeanProbe.java >"$work/ServletCdiSelfBeanProbe.java"
    javac --release 17 -cp "$tomcat:$weld" -d "$classes" "$work/ServletCdiSelfBeanProbe.java"
    if java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log"; then
        echo "Weld accepted invalid metadata $failure" >&2
        exit 1
    fi
    grep -q "$expected" "$work/weld.log" || { cat "$work/weld.log" >&2; exit 1; }
    jar cf "$work/invalid.war" -C "$work/app" .
    if "$cli" wasm "$work/invalid.war" -o "$work/invalid.wasm" 2>"$work/compiler.log"; then
        echo "unjw accepted invalid metadata $failure" >&2
        exit 1
    fi
    grep -Fq 'Bean injection requires the exact declaring bean type' "$work/compiler.log" || { cat "$work/compiler.log" >&2; exit 1; }
    echo "PASS CDI invalid bean metadata $failure"
done
