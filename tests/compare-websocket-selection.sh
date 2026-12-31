#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}/org/apache/tomcat/embed
version=11.0.27
cp="$repo/tomcat-embed-websocket/$version/tomcat-embed-websocket-$version.jar:$repo/tomcat-embed-core/$version/tomcat-embed-core-$version.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
web="$work/app/WEB-INF"
mkdir -p "$web/lib" "$work/jar"
javac --release 17 -cp "$cp" -d "$web/classes" tests/fixtures/WebSocketSelectionProbe.java
mv "$web/classes/WebSocketSelectionProbe"\${Library,Other}.class "$work/jar/"
jar cf "$web/lib/endpoints.jar" -C "$work/jar" .
jar cf "$work/app.war" -C "$work/app" .
"$cli" compile --java-version 25 "$work/app.war" -o "$work/app.wasm"
run() {
    python3 tests/fixtures/serve_injection.py "$cli" "$work/app.wasm" "$@" /status /status
}
run >"$work/status"
diff -u <(printf '3/3/3\n3/3/3\n') "$work/status"
for property in '-Dselect.other=true' '-Dservice.path=/room/{x}'; do
    if run "$property" >"$work/log" 2>&1; then
        echo "Expected deployment conflict for $property" >&2
        exit 1
    fi
    grep -F 'equivalent WebSocket endpoint path' "$work/log" || { cat "$work/log" >&2; exit 1; }
done
echo 'PASS ServerApplicationConfig per archive, union and startup selection'
