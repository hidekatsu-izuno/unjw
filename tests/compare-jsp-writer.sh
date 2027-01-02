#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
api=${UNJW_JASPER:-$HOME/.m2/repository/org/apache/tomcat/embed/tomcat-embed-jasper/11.0.27/tomcat-embed-jasper-11.0.27.jar}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for probe in JspWriterProbe JspTagProbe; do
    javac --release 17 -cp "$api" -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
    "${UNJW_REFERENCE_JAVA:-java}" -cp "$api:$work/$probe" "$probe" >"$work/expected"
    "$cli" wasm --java-version 17 "$work/$probe.jar" -o "$work/$probe.wasm"
    "$cli" run "$work/$probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe"
done
