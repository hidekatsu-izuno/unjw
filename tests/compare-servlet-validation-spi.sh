#!/usr/bin/env bash
# Explicit Jakarta Validation provider selection from a nested library.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_VALIDATION_API:-$repo/jakarta/validation/jakarta.validation-api/3.1.1/jakarta.validation-api-3.1.1.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
web="$work/app/WEB-INF"
mkdir -p "$web/lib" "$work/provider/META-INF/services"
javac --release 17 -cp "$api" -d "$work/provider" tests/fixtures/ValidationSpiProbe.java
echo 'ValidationSpiProbe$Provider' >"$work/provider/META-INF/services/jakarta.validation.spi.ValidationProvider"
jar cf "$web/lib/provider.jar" -C "$work/provider" .
cp="$api:$tomcat:$web/lib/provider.jar"
javac --release 17 -cp "$cp" -d "$web/classes" tests/fixtures/ServletValidationSpiProbe.java
"${UNJW_REFERENCE_JAVA:-java}" -cp "$cp:$web/classes" ServletValidationSpiProbe >"$work/log"
# ValidationSpiProbe also reports the individual bootstrap callbacks.
grep '^second/service/' "$work/log" >"$work/expected"
test "$(wc -l <"$work/expected")" -eq 2
jar cf "$work/app.war" -C "$work/app" .
for mode in core component; do
    flags=()
    if [[ $mode == component ]]; then flags+=(--wasi-http-component); fi
    "$cli" compile --java-version 17 "${flags[@]}" "$work/app.war" -o "$work/app.wasm"
    python3 tests/fixtures/serve_injection.py "$cli" "$work/app.wasm" /provider /provider >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS ServletValidationSpiProbe ($mode)"
done
