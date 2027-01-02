#!/usr/bin/env bash
# JSP 3 still declares the legacy getRootCause accessor removed in JSP 4.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_JSP3_API:-$repo/org/mortbay/jasper/apache-jsp/10.0.27/apache-jsp-10.0.27.jar}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=JspExceptionProbe
source=tests/fixtures/$probe.java
for namespace in jakarta javax; do
    if [[ $namespace == javax ]]; then
        [[ -n ${UNJW_JSP2_API:-} ]] || continue
        api=$UNJW_JSP2_API
        sed 's/^import jakarta\.servlet\./import javax.servlet./' "$source" >"$work/$probe.java"
        source=$work/$probe.java
    fi
    classes=$work/$namespace
    javac --release 8 -Xlint:-options -cp "$api" -d "$classes" "$source"
    jar cfe "$classes.jar" "$probe" -C "$classes" .
    "${UNJW_REFERENCE_JAVA:-java}" -cp "$classes:$api" "$probe" >"$work/expected"
    "$cli" wasm --java-version 17 "$classes.jar" -o "$classes.wasm"
    "$cli" run "$classes.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe ($namespace)"
done
