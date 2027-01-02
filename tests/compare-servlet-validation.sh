#!/usr/bin/env bash
# Weld SE and Hibernate Validator's CDI extension are only on the reference classpath.
set -euo pipefail
cd "$(dirname "$0")/.."
repo="${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}"
weld="${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}"
version=9.1.6.Final
hv="$repo/org/hibernate/validator"
extension="${UNJW_HV_CDI:-$hv/hibernate-validator-cdi/$version/hibernate-validator-cdi-$version.jar}"
api="$repo/jakarta/validation/jakarta.validation-api/3.1.1/jakarta.validation-api-3.1.1.jar"
tomcat="$repo/org/apache/tomcat/embed"
compile="$weld:$api:$tomcat/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
deps="$compile:$extension:$hv/hibernate-validator/$version/hibernate-validator-$version.jar"
deps="$deps:$repo/com/fasterxml/classmate/1.8.0/classmate-1.8.0.jar:$repo/org/jboss/logging/jboss-logging/3.6.3.Final/jboss-logging-3.6.3.Final.jar"
deps="$deps:$tomcat/tomcat-embed-el/11.0.27/tomcat-embed-el-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/app/WEB-INF/classes"
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;
import org.hibernate.validator.cdi.ValidationExtension;
import probe.ServletValidationProbe;
import probe.ServletValidationMethodProbe;
import probe.ServletValidationConstructorProbe;
class Reference {
    public static void main(String[] args) {
        var weld = new Weld().disableDiscovery().addExtension(new ValidationExtension())
            .addBeanClasses(ServletValidationProbe.class, ServletValidationProbe.Service.class,
                ServletValidationProbe.Products.class, ServletValidationMethodProbe.class,
                ServletValidationMethodProbe.Outer.class, ServletValidationMethodProbe.Inner.class,
                ServletValidationMethodProbe.Service.class, ServletValidationConstructorProbe.class,
                ServletValidationConstructorProbe.Input.class, ServletValidationConstructorProbe.Before.class,
                ServletValidationConstructorProbe.After.class, ServletValidationConstructorProbe.Good.class);
        try (var c = weld.initialize()) {
            var servlet = c.select(ServletValidationProbe.class).get();
            System.out.println(servlet.check());
            System.out.println(servlet.check());
            var methods = c.select(ServletValidationMethodProbe.class).get();
            System.out.println(methods.check());
            System.out.println(methods.check());
            var constructors = c.select(ServletValidationConstructorProbe.class).get();
            System.out.println(constructors.check());
            System.out.println(constructors.check());
        }
    }
}
JAVA
javac --release 17 -cp "$compile" -d "$classes" tests/fixtures/ServletValidation{,Method,Constructor}Probe.java
javac --release 17 -cp "$classes:$deps" -d "$work/ref" "$work/Reference.java"
config=${VALIDATION_EXECUTABLES:-default}
if [[ $config != default ]]; then
    mkdir -p "$classes/META-INF"
    case "$config" in
        disabled) enabled=false; types=ALL ;;
        none) enabled=true; types=NONE ;;
        all) enabled=true; types=ALL ;;
        *) exit 2 ;;
    esac
    cat >"$classes/META-INF/validation.xml" <<XML
<validation-config xmlns="https://jakarta.ee/xml/ns/validation/configuration" version="3.1">
  <executable-validation enabled="$enabled">
    <default-validated-executable-types>
      <executable-type>$types</executable-type>
    </default-validated-executable-types>
  </executable-validation>
</validation-config>
XML
fi
java -cp "$work/ref:$classes:$deps" Reference >"$work/expected"
cat "$work/expected"
jar cf "$work/app.war" -C "$work/app" .
cli=target/debug/unjw
for mode in core component; do
    flags=()
    if [[ $mode == component ]]; then flags+=(--wasi-http-component); fi
    "$cli" wasm "${flags[@]}" "$work/app.war" -o "$work/$mode.wasm"
    python3 tests/fixtures/serve_injection.py "$cli" "$work/$mode.wasm" / / /methods /methods /constructors /constructors >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS ServletValidationProbe $config $mode"
done
