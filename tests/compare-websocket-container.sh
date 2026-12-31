#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}/org/apache/tomcat/embed
version=11.0.27
cp="$repo/tomcat-embed-websocket/$version/tomcat-embed-websocket-$version.jar:$repo/tomcat-embed-core/$version/tomcat-embed-core-$version.jar"
if [[ ${1:-} == --configurator || $# == 0 ]]; then
    javac --release 17 -cp "$cp" -d "$work/configurator" tests/fixtures/WebSocketConfiguratorProbe.java
    jar cfe "$work/configurator.jar" WebSocketConfiguratorProbe -C "$work/configurator" .
    peer=(python3 tests/fixtures/websocket_frames.py --jakarta-configurator)
    "${peer[@]}" java -cp "$work/configurator.jar:$cp" WebSocketConfiguratorProbe >"$work/reference"
    "${peer[@]}" target/debug/unjw run --java-version 25 --allow-outgoing '127.0.0.1:{port}' "$work/configurator.jar" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo 'PASS WebSocketConfiguratorProbe'
    if [[ ${1:-} == --configurator ]]; then exit 0; fi
fi
if [[ ${1:-} == --opening || $# == 0 ]]; then
    javac --release 17 -cp "$cp" -d "$work/opening" tests/fixtures/WebSocketOpeningFailureProbe.java
    jar cfe "$work/opening.jar" WebSocketOpeningFailureProbe -C "$work/opening" .
    python3 tests/fixtures/websocket_frames.py --jakarta-opening target/debug/unjw run \
        --java-version 25 --allow-outgoing '127.0.0.1:{port}' "$work/opening.jar" -- >"$work/actual"
    echo 'open error close 1006' | diff -u - "$work/actual"
    echo 'PASS WebSocketOpeningFailureProbe'
    if [[ ${1:-} == --opening ]]; then exit 0; fi
fi
if [[ ${1:-} != --deadlines ]]; then
    javac --release 17 -cp "$cp" -d "$work/terminal" tests/fixtures/WebSocketTerminalProbe.java
    jar cfe "$work/terminal.jar" WebSocketTerminalProbe -C "$work/terminal" .
    python3 tests/fixtures/websocket_frames.py --jakarta-terminal target/debug/unjw run \
        --java-version 25 --allow-outgoing '127.0.0.1:{port}' "$work/terminal.jar" -- \
        >"$work/actual" 2>"$work/errors" || { cat "$work/errors" >&2; exit 1; }
    printf '/invalid error close 1006\n/utf8 error close 1006\n' | diff -u - "$work/actual"
    [[ $(grep -Fc 'WebSocket onError failed: java.lang.IllegalStateException' "$work/errors") == 2 ]]
    if grep -Fq 'private-error-marker' "$work/errors"; then exit 1; fi
    echo 'PASS WebSocketTerminalProbe'
    if [[ ${1:-} == --terminal ]]; then exit 0; fi
fi

javac --release 17 -cp "$cp" -d "$work/deadlines" tests/fixtures/WebSocketDeadlineProbe.java
jar cfe "$work/deadlines.jar" WebSocketDeadlineProbe -C "$work/deadlines" .
peer=(python3 tests/fixtures/websocket_frames.py --jakarta-deadline)
"${peer[@]}" java -cp "$work/deadlines.jar:$cp" WebSocketDeadlineProbe >"$work/reference" 2>"$work/reference.err" || {
    tail -40 "$work/reference.err" >&2
    exit 1
}
"${peer[@]}" target/debug/unjw run --java-version 25 --allow-outgoing '127.0.0.1:{port}' "$work/deadlines.jar" -- >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo 'PASS WebSocketDeadlineProbe'
if [[ ${1:-} == --deadlines ]]; then exit 0; fi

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
