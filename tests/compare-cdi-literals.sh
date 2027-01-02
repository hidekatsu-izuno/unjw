#!/usr/bin/env bash
# API JARs supply the reference implementation and javac declarations only.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for namespace in jakarta javax; do
    if [[ $namespace == jakarta ]]; then
        api=${CDI_API_JAR:-$repo/jakarta/enterprise/jakarta.enterprise.cdi-api/4.1.0/jakarta.enterprise.cdi-api-4.1.0.jar}
        inject=${UNJW_INJECT:-$repo/jakarta/inject/jakarta.inject-api/2.0.1/jakarta.inject-api-2.0.1.jar}
    else
        api=${UNJW_CDI2:-$repo/javax/enterprise/cdi-api/2.0.SP1/cdi-api-2.0.SP1.jar}
        inject=${UNJW_JAVAX_INJECT:-$repo/javax/inject/javax.inject/1/javax.inject-1.jar}
    fi
    classes="$work/$namespace"
    sed "s/^import jakarta\./import $namespace./" tests/fixtures/CdiLiteralProbe.java >"$work/CdiLiteralProbe.java"
    javac --release 25 -cp "$api:$inject" -d "$classes" "$work/CdiLiteralProbe.java"
    jar cfe "$work/app.jar" CdiLiteralProbe -C "$classes" .
    # The runtime canonicalizes legacy API names to jakarta at link time.
    "$java" -cp "$classes:$api:$inject" CdiLiteralProbe |
        sed -e 's/javax\.enterprise\./jakarta.enterprise./g' -e 's/javax\.inject\./jakarta.inject./g' >"$work/ref"
    "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" >"$work/actual"
    diff -u "$work/ref" "$work/actual"
    echo "PASS CdiLiteralProbe ($namespace)"
done
