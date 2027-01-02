#!/usr/bin/env bash
# Compare Weld's enabled decorators with a WAR containing application classes only.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
legacy="${UNJW_TOMCAT9:-$repo/org/apache/tomcat/embed/tomcat-embed-core/9.0.118/tomcat-embed-core-9.0.118.jar}"
legacy+=":${UNJW_CDI2:-$repo/javax/enterprise/cdi-api/2.0.SP1/cdi-api-2.0.SP1.jar}"
legacy+=":$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
legacy+=":$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;
import probe.ServletDecoratorProbe;
import probe.ServletDecoratorProbe.*;
class Reference {
    public static void main(String[] args) {
        Weld weld = new Weld().disableDiscovery().addBeanClasses(ServletDecoratorProbe.class,
            Maker.class, ProductDecorator.class,
            Plain.class, Seal.class, Border.class, Shared.class, Label.class, Outer.class, Inner.class, XmlEnabled.class,
            Counter.class, InfoDecorator.class, StatsField.class, StatsConstructor.class, StatsInitializer.class,
            Disabled.class, Special.class, Words.class, Numbers.class, WordDecorator.class)
            .enableDecorators(XmlEnabled.class);
        try (var container = weld.initialize()) {
            var app = container.select(ServletDecoratorProbe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
for namespace in jakarta javax; do
    classes="$work/$namespace/WEB-INF/classes"
    cp="$tomcat:$weld"
    if [[ $namespace == javax ]]; then cp=$legacy; fi
    sed "s/^import jakarta\./import $namespace./" tests/fixtures/ServletDecoratorProbe.java >"$work/ServletDecoratorProbe.java"
    javac --release 17 -cp "$cp" -d "$classes" "$work/ServletDecoratorProbe.java"
    if [[ $namespace == jakarta ]]; then
        javac -cp "$classes:$cp" -d "$work/ref" "$work/Reference.java"
        java -cp "$work/ref:$classes:$cp" Reference >"$work/expected"
        grep -Fxq 'true field1(xml(plain1)) field1(xml(plain1)) field1(constructor(xml(shared1))) field2(constructor(xml(shared2))) only(words) numbers field(n=5) 13 info(count=5) info(count=5) field3(constructor(xml(shared3))) shared3 shared4 field1(xml(plain11)) plain12:12 field1(xml(plain1)):1 [seal1] [seal2]:2' "$work/expected"
    fi
    cat >"$work/$namespace/WEB-INF/beans.xml" <<'XML'
<beans bean-discovery-mode="annotated">
    <decorators><class>probe.ServletDecoratorProbe$XmlEnabled</class></decorators>
</beans>
XML
    jar cf "$work/app.war" -C "$work/$namespace" .
    "$cli" wasm "$work/app.war" -o "$work/app.wasm"
    "$cli" wasm --wasi-http-component "$work/app.war" -o "$work/app.component.wasm"
    for artifact in app.wasm app.component.wasm; do
        python3 tests/fixtures/serve_injection.py "$cli" "$work/$artifact" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS ServletDecoratorProbe ($namespace, $artifact)"
    done
done

# Invalid decorators are definition errors, not alternative beans.
classes="$work/jakarta/WEB-INF/classes"
for mode in missing multiple unrelated finalmethod finalclass; do
    if [[ $mode == finalmethod ]]; then
        sed 's/public String text() { return "plain"/public final String text() { return "plain"/' \
            tests/fixtures/ServletDecoratorProbe.java >"$work/ServletDecoratorProbe.java"
    elif [[ $mode == finalclass ]]; then
        sed 's/class Plain extends/final class Plain extends/' \
            tests/fixtures/ServletDecoratorProbe.java >"$work/ServletDecoratorProbe.java"
    elif [[ $mode == unrelated ]]; then
        sed '/public abstract long total(double factor);/a\        public abstract void absent();' \
            tests/fixtures/ServletDecoratorProbe.java >"$work/ServletDecoratorProbe.java"
    elif [[ $mode == missing ]]; then
        sed 's/@Inject @Delegate @Any private Message next;/private Message next;/' \
            tests/fixtures/ServletDecoratorProbe.java >"$work/ServletDecoratorProbe.java"
    else
        sed 's/@Inject @Delegate @Any private Message next;/& @Inject @Delegate Message duplicate;/' \
            tests/fixtures/ServletDecoratorProbe.java >"$work/ServletDecoratorProbe.java"
    fi
    javac --release 17 -cp "$tomcat:$weld" -d "$classes" "$work/ServletDecoratorProbe.java"
    if java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/weld-error" 2>&1; then
        echo "Weld accepted $mode decorator" >&2
        exit 1
    fi
    if [[ $mode == finalmethod ]]; then
        grep -Fq 'WELD-001503' "$work/weld-error"
        diagnostic='with final method probe/ServletDecoratorProbe$PlainBase.text'
    elif [[ $mode == finalclass ]]; then
        grep -Fq 'WELD-000073' "$work/weld-error"
        diagnostic='cannot decorate final bean'
    elif [[ $mode == unrelated ]]; then
        grep -Fq 'WELD-000090' "$work/weld-error"
        diagnostic='is not a delegate method'
    else
        grep -qi 'delegate' "$work/weld-error"
        diagnostic='must declare exactly one @Delegate injection point'
    fi
    jar cf "$work/invalid.war" -C "$work/jakarta" .
    if "$cli" wasm "$work/invalid.war" -o "$work/invalid.wasm" >"$work/compiler-error" 2>&1; then
        echo "unjw accepted $mode decorator" >&2
        exit 1
    fi
    grep -Fq "$diagnostic" "$work/compiler-error"
    echo "PASS ServletDecoratorProbe ($mode decorator)"
done
