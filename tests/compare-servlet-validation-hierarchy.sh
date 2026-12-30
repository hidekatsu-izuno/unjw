#!/usr/bin/env bash
# Jakarta Validation 3.1 ValidateOnExecution inheritance, including invalid overrides.
set -euo pipefail
cd "$(dirname "$0")/.."
repo="${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}"
weld="${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}"
if [[ ! -f "$weld" && -z ${UNJW_WELD:-} ]]; then
    # This probe only needs the CDI interfaces to compile the WAR.
    weld="$repo/jakarta/enterprise/jakarta.enterprise.cdi-api/4.1.0/jakarta.enterprise.cdi-api-4.1.0.jar"
    weld+=":$repo/jakarta/enterprise/jakarta.enterprise.lang-model/4.1.0/jakarta.enterprise.lang-model-4.1.0.jar"
    weld+=":$repo/jakarta/inject/jakarta.inject-api/2.0.1/jakarta.inject-api-2.0.1.jar"
fi
api="$repo/jakarta/validation/jakarta.validation-api/3.1.1/jakarta.validation-api-3.1.1.jar"
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -cp "$weld:$api:$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletValidationHierarchyProbe.java \
    tests/fixtures/ServletValidationHierarchyProbe/other/PackageBase.java
services="$work/app/WEB-INF/classes/META-INF/services"
mkdir -p "$services"
printf '%s\n' 'probe.ServletValidationHierarchyProbe$Extension' >"$services/jakarta.enterprise.inject.build.compatible.spi.BuildCompatibleExtension"
jar cf "$work/app.war" -C "$work/app" .
expected='null/null/violation/null/violation/violation/ValidationException/ValidationException/violation/violation/valid/violation/violation/overload/valid/null/violation/null/null/violation/violation/violation/violation/null/null/empty/violation/ValidationException/ValidationException/false/6'
printf '%s\n' "$expected" "$expected" >"$work/expected"
cli=target/debug/unjw
for mode in core component; do
    flags=()
    if [[ $mode == component ]]; then flags+=(--wasi-http-component); fi
    "$cli" compile "${flags[@]}" "$work/app.war" -o "$work/app.wasm"
    python3 tests/fixtures/serve_injection.py "$cli" "$work/app.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS CDI validation inheritance $mode"
done
