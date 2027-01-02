#!/usr/bin/env bash
# Only the reference JVM and javac receive the JSP API jar.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_JSP4_API:-$repo/jakarta/servlet/jsp/jakarta.servlet.jsp-api/4.0.0/jakarta.servlet.jsp-api-4.0.0.jar}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- JspTag{Data,Attribute,Library,Info}Probe; fi
for namespace in jakarta javax; do
    if [[ $namespace == javax ]]; then
        [[ -n ${UNJW_JSP2_API:-} ]] || continue
        api=$UNJW_JSP2_API
    fi
    for probe in "$@"; do
        classes=$work/$namespace-$probe
        sed "s/^import jakarta\.servlet\./import $namespace.servlet./" "tests/fixtures/$probe.java" >"$work/$probe.java"
        javac --release 17 -cp "$api" -d "$classes" "$work/$probe.java"
        jar cfe "$classes.jar" "$probe" -C "$classes" .
        "${UNJW_REFERENCE_JAVA:-java}" -cp "$classes:$api" "$probe" >"$work/expected" 2>"$work/expected.err" || { cat "$work/expected.err" >&2; exit 1; }
        "$cli" wasm --java-version 17 "$classes.jar" -o "$classes.wasm"
        "$cli" run "$classes.wasm" >"$work/actual" 2>"$work/actual.err" || { cat "$work/actual.err" >&2; exit 1; }
        diff -u "$work/expected" "$work/actual"
        diff -u "$work/expected.err" "$work/actual.err"
        echo "PASS $probe ($namespace)"
    done
done
