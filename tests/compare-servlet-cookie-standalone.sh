#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
probe=ServletCookieStandaloneProbe
javac --release 17 -cp "$tomcat" -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
java -cp "$work/app.jar:$tomcat" "$probe" >"$work/ref"
for version in 17 25; do
    target/debug/unjw wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS standalone Servlet Cookie (Java $version)"
done
