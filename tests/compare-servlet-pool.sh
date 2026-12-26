#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/*:$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/*"
mkdir -p "$work/tomcat/webapps" "$work/app/WEB-INF/classes"
javac --release 17 -cp "$cp" -d "$work" tests/fixtures/ServletReferenceServer.java
javac --release 17 -cp "$cp" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletPoolProbe.java
cat >"$work/app/WEB-INF/web.xml" <<'XML'
<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.0">
  <listener><listener-class>ServletPoolProbe</listener-class></listener>
  <servlet><servlet-name>tasks</servlet-name><servlet-class>ServletPoolProbe</servlet-class></servlet>
  <servlet-mapping><servlet-name>tasks</servlet-name><url-pattern>/tasks</url-pattern></servlet-mapping>
</web-app>
XML
jar cf "$work/app.war" -C "$work/app" .
python3 tests/fixtures/compare_servlet_pool.py java -cp "$work:$cp" ServletReferenceServer "$work/tomcat" "$work/app.war" --lifecycle
"$cli" wasm --java-version 25 "$work/app.war" -o "$work/app.wasm"
python3 tests/fixtures/compare_servlet_pool.py "$cli" run --listen 127.0.0.1:0 "$work/app.wasm"
