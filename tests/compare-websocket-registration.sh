#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}/org/apache/tomcat/embed
version=11.0.27
cp="$repo/tomcat-embed-websocket/$version/tomcat-embed-websocket-$version.jar:$repo/tomcat-embed-core/$version/tomcat-embed-core-$version.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 17 -cp "$cp" -d "$work/app/WEB-INF/classes" tests/fixtures/WebSocketRegistrationProbe.java
services="$work/app/WEB-INF/classes/META-INF/services"
mkdir -p "$services"
echo 'WebSocketRegistrationProbe$Initializer' >"$services/jakarta.servlet.ServletContainerInitializer"
jar cf "$work/app.war" -C "$work/app" .
"$cli" compile --java-version 25 "$work/app.war" -o "$work/app.wasm"
python3 tests/fixtures/serve_injection.py "$cli" "$work/app.wasm" /status /status >"$work/status"
diff -u <(printf 'true/5/12345\ntrue/5/12345\n') "$work/status"
echo 'PASS ServerContainer registration, duplicate submission and deployment errors'
