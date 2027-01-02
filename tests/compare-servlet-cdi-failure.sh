#!/usr/bin/env bash
# Check failure isolation independently. Weld SE 6.0.3.Final retains
# dependencies of failed creations beyond the failed Provider.get().
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/web/WEB-INF/classes"
javac --release 17 -cp "$tomcat:$weld" -d "$classes" tests/fixtures/ServletCdiFailureProbe.java
jar cf "$work/app.war" -C "$work/web" .
"$cli" wasm "$work/app.war" -o "$work/app.wasm"
python3 tests/fixtures/serve_injection.py "$cli" "$work/app.wasm" >"$work/actual"
# Each request keeps only the two successful products. Failed clients must
# never receive @PreDestroy, and earlier client resources must remain open.
printf '%s\n' 'ok/2:0:false/2:0:false/2:0:false/2:0:false' 'ok/4:0:false/4:0:false/4:0:false/4:0:false' | diff -u - "$work/actual"
echo 'PASS CDI constructor, post-construct and producer failure cleanup'
