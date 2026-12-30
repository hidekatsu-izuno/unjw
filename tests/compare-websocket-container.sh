#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}/org/apache/tomcat/embed
version=11.0.27
cp="$repo/tomcat-embed-websocket/$version/tomcat-embed-websocket-$version.jar:$repo/tomcat-embed-core/$version/tomcat-embed-core-$version.jar"
javac --release 17 -cp "$cp" -d "$work/classes" tests/fixtures/WebSocketContainerProbe.java
jar cfe "$work/app.jar" WebSocketContainerProbe -C "$work/classes" .
java -cp "$work/app.jar:$cp" WebSocketContainerProbe >"$work/reference"
target/debug/unjw run --java-version 25 "$work/app.jar" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo 'PASS WebSocketContainerProbe'

javac --release 17 -cp "$cp" -d "$work/client" tests/fixtures/WebSocketClientProbe.java
jar cfe "$work/client.jar" WebSocketClientProbe -C "$work/client" .
peer=(python3 tests/fixtures/websocket_frames.py --jakarta)
"${peer[@]}" java -cp "$work/client.jar:$cp" WebSocketClientProbe >"$work/reference"
"${peer[@]}" target/debug/unjw run --java-version 25 --allow-outgoing '127.0.0.1:{port}' "$work/client.jar" -- >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo 'PASS WebSocketClientProbe'

javac --release 17 -cp "$cp" -d "$work/codecs" tests/fixtures/WebSocketCodecProbe.java
jar cfe "$work/codecs.jar" WebSocketCodecProbe -C "$work/codecs" .
peer=(python3 tests/fixtures/websocket_frames.py --jakarta-codecs)
"${peer[@]}" java -cp "$work/codecs.jar:$cp" WebSocketCodecProbe >"$work/reference"
"${peer[@]}" target/debug/unjw run --java-version 25 --allow-outgoing '127.0.0.1:{port}' "$work/codecs.jar" -- >"$work/actual" 2>"$work/errors" || { cat "$work/errors" >&2; exit 1; }
[[ $(grep -Fc 'Unhandled WebSocket error: jakarta.websocket.DecodeException' "$work/errors") == 1 ]]
[[ $(grep -Fc 'WebSocket onError failed: java.lang.IllegalStateException' "$work/errors") == 1 ]]
if grep -Fq 'private-message-marker' "$work/errors"; then
    echo "WebSocket error diagnostic included a private message" >&2
    exit 1
fi
diff -u "$work/reference" "$work/actual"
echo 'PASS WebSocketCodecProbe'

openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=127.0.0.1 \
    -addext subjectAltName=IP:127.0.0.1 -keyout "$work/peer.key" -out "$work/peer.pem" \
    2>"$work/openssl.log" || { cat "$work/openssl.log" >&2; exit 1; }
javac --release 17 -cp "$cp" -d "$work/tls" tests/fixtures/WebSocketContextProbe.java
jar cfe "$work/tls.jar" WebSocketContextProbe -C "$work/tls" . -C "$work" peer.pem
peer=(python3 tests/fixtures/websocket_frames.py --jakarta-tls "$work/peer.pem" "$work/peer.key")
"${peer[@]}" java -cp "$work/tls.jar:$cp" WebSocketContextProbe >"$work/reference"
"${peer[@]}" target/debug/unjw run --java-version 25 --allow-outgoing '127.0.0.1:{port}' "$work/tls.jar" -- >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo 'PASS WebSocketContextProbe'
