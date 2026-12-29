#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/app/WEB-INF/classes"
mkdir -p "$classes"
javac --release 17 -cp "$api" -d "$classes" tests/fixtures/JakartaAuthRegistryProbe.java
jar cf "$work/auth.war" -C "$work/app" .
"$cli" wasm "$work/auth.war" -o "$work/auth.wasm"
UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-180} UNJW_CAPTURE_LINE=module-unregistered python3 tests/fixtures/serve_injection.py "$cli" "$work/auth.wasm" /registry '/registry?cleanup=1' >"$work/result"
diff -u - "$work/result" <<'EXPECTED'
registered
removed
module-unregistered
EXPECTED
