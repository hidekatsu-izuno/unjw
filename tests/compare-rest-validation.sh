#!/usr/bin/env bash
# Reference server only. The test WAR contains neither a validation provider nor Jersey.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo="${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}"
mvn -q -B -f tests/rest/pom.xml org.apache.maven.plugins:maven-dependency-plugin:3.8.1:build-classpath -Dmdep.outputFile="$work/classpath"
api="$repo/jakarta/validation/jakarta.validation-api/3.1.1/jakarta.validation-api-3.1.1.jar"
jersey="${UNJW_JERSEY_VALIDATION:-$repo/org/glassfish/jersey/ext/jersey-bean-validation/4.0.0/jersey-bean-validation-4.0.0.jar}"
if [[ ! -f $jersey && -z ${UNJW_JERSEY_VALIDATION:-} ]]; then
    mvn -q -B -f tests/rest/pom.xml -Dmaven.repo.local="$repo" \
        org.apache.maven.plugins:maven-dependency-plugin:3.8.1:get \
        -Dartifact=org.glassfish.jersey.ext:jersey-bean-validation:4.0.0 -Dtransitive=false
fi
deps="$api:$jersey:$repo/org/hibernate/validator/hibernate-validator/9.1.6.Final/hibernate-validator-9.1.6.Final.jar"
deps="$deps:$repo/com/fasterxml/classmate/1.8.0/classmate-1.8.0.jar:$repo/org/jboss/logging/jboss-logging/3.6.3.Final/jboss-logging-3.6.3.Final.jar"
deps="$deps:$repo/org/apache/tomcat/embed/tomcat-embed-el/11.0.27/tomcat-embed-el-11.0.27.jar:$(cat "$work/classpath")"
classes="$work/app/WEB-INF/classes"
javac --release 17 -cp "$deps" -d "$classes" tests/rest/{Api,Validated}.java
javac --release 17 -cp "$classes:$deps" -d "$work" tests/rest/Reference.java
cli=target/debug/unjw
compare_validation() {
    local mode=$1 root=${2:-$work/app}
    jar cf "$work/app.war" -C "$root" .
    "$cli" wasm --java-version 25 "$work/app.war" -o "$work/app.wasm"
    "$cli" wasm --java-version 25 --wasi-http-component "$work/app.war" -o "$work/app.component.wasm"
    python3 tests/rest/compare.py "$work:$root/WEB-INF/classes:$deps" "$cli" "$mode" "$work/app.wasm" "$work/app.component.wasm"
}
# Isolate providers so that the default 400/500 cases still have no mapper.
javac --release 17 -cp "$deps" -d "$work/mappers/WEB-INF/classes" tests/rest/{Api,ValidationMapped}.java
compare_validation --validation-mappers "$work/mappers"
javac --release 17 -cp "$deps" -d "$work/fallback/WEB-INF/classes" tests/rest/{Api,ValidationFallback}.java
compare_validation --validation-fallback "$work/fallback"
compare_validation --validation
hierarchy="$work/hierarchy"
javac --release 17 -cp "$deps" -d "$hierarchy/WEB-INF/classes" tests/rest/{Api,ExecutionBase,ValidationHierarchy}.java
compare_validation --validation-hierarchy "$hierarchy"
mkdir -p "$hierarchy/WEB-INF/classes/META-INF"
mkdir -p "$classes/META-INF"
for mode in disabled none; do
    enabled=true
    types=NONE
    if [[ $mode == disabled ]]; then enabled=false; types=ALL; fi
    cat >"$classes/META-INF/validation.xml" <<XML
<validation-config xmlns="https://jakarta.ee/xml/ns/validation/configuration" version="3.1">
  <executable-validation enabled="$enabled">
    <default-validated-executable-types>
      <executable-type>$types</executable-type>
    </default-validated-executable-types>
  </executable-validation>
</validation-config>
XML
    compare_validation "--validation-$mode"
    cp "$classes/META-INF/validation.xml" "$hierarchy/WEB-INF/classes/META-INF/"
    compare_validation "--validation-hierarchy-$mode" "$hierarchy"
done
cat >"$classes/META-INF/validation.xml" <<'XML'
<validation-config xmlns="https://jakarta.ee/xml/ns/validation/configuration" version="3.1">
  <constraint-mapping>META-INF/rest-constraints.xml</constraint-mapping>
</validation-config>
XML
cat >"$classes/META-INF/rest-constraints.xml" <<'XML'
<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
  <bean class="example.Validated" ignore-annotations="false">
    <method name="mapped">
      <parameter type="java.lang.String">
        <constraint annotation="jakarta.validation.constraints.NotNull"/>
      </parameter>
      <return-value>
        <constraint annotation="jakarta.validation.constraints.Size">
          <element name="min">2</element>
        </constraint>
      </return-value>
    </method>
  </bean>
  <bean class="example.Validated$Broken"/>
</constraint-mappings>
XML
compare_validation --validation-mapped
