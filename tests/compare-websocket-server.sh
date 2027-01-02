#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}/jakarta
extra=()
source tests/jakarta-extension-jars.sh
classpath=$(IFS=:; echo "${extra[*]}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -cp "$classpath" -d "$work/classes" tests/fixtures/WebSocketServerProbe.java
jar cfe "$work/app.jar" WebSocketServerProbe -C "$work/classes" .
java -cp "$work/app.jar:$classpath" WebSocketServerProbe >"$work/expected"
cli=target/debug/unjw
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run "$work/app.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
# The standalone API jar has no provider for the default configurator.
"$cli" run "$work/app.wasm" -- javax.websocket.server.ServerEndpointConfig >"$work/provider"
diff -u <(echo OK) "$work/provider"
echo "PASS WebSocketServerProbe"
