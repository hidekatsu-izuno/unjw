#!/usr/bin/env bash
# Standalone applications install their own JSP factory before using it.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_JSP4_API:-$repo/jakarta/servlet/jsp/jakarta.servlet.jsp-api/4.0.0/jakarta.servlet.jsp-api-4.0.0.jar}
servlet=$repo/jakarta/servlet/jakarta.servlet-api/6.1.0/jakarta.servlet-api-6.1.0.jar
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=JspFactoryProbe
source=tests/fixtures/$probe.java
for namespace in jakarta javax; do
    if [[ $namespace == javax ]]; then
        [[ -n ${UNJW_JSP2_API:-} ]] || continue
        api=$UNJW_JSP2_API
        servlet=${UNJW_SERVLET2_API:-$repo/javax/servlet/servlet-api/2.5/servlet-api-2.5.jar}
        sed 's/^import jakarta\.servlet\./import javax.servlet./' "$source" >"$work/$probe.java"
        source=$work/$probe.java
    fi
    classes=$work/$namespace
    javac --release 17 -cp "$api:$servlet" -d "$classes" "$source"
    jar cfe "$classes.jar" "$probe" -C "$classes" .
    "${UNJW_REFERENCE_JAVA:-java}" -cp "$classes:$api:$servlet" "$probe" >"$work/expected"
    "$cli" wasm --java-version 17 "$classes.jar" -o "$classes.wasm"
    "$cli" run "$classes.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe ($namespace)"
done
