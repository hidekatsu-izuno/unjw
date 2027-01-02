#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_TAGS_API:-$repo/jakarta/servlet/jsp/jstl/jakarta.servlet.jsp.jstl-api/3.0.2/jakarta.servlet.jsp.jstl-api-3.0.2.jar}
jsp=${UNJW_JSP4_API:-$repo/jakarta/servlet/jsp/jakarta.servlet.jsp-api/4.0.0/jakarta.servlet.jsp-api-4.0.0.jar}
el=${UNJW_EL_API:-$repo/org/apache/tomcat/embed/tomcat-embed-el/11.0.27/tomcat-embed-el-11.0.27.jar}
servlet=$repo/jakarta/servlet/jakarta.servlet-api/6.1.0/jakarta.servlet-api-6.1.0.jar
cp="$api:$jsp:$el:$servlet"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- Jstl{Conditional,Expression,Loop,Permitted,ScriptFree}Probe; fi
for probe in "$@"; do
    javac --release 17 -cp "$cp" -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
    "${UNJW_REFERENCE_JAVA:-java}" -cp "$work/$probe:$cp" "$probe" >"$work/expected"
    "$cli" wasm --java-version 17 "$work/$probe.jar" -o "$work/$probe.wasm"
    "$cli" run "$work/$probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe"
done
