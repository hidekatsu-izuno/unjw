#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
annotations="$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"
cli=target/debug/unjw
mkdir -p "$work/app/WEB-INF/classes" "$work/app/META-INF" "$work/server"
javac --release 17 -cp "$tomcat" -d "$work/server" tests/fixtures/ServletReferenceServer.java
javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletTomcatContextProbe.java
cat > "$work/app/WEB-INF/web.xml" <<'XML'
<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">
  <context-param><param-name>keep</param-name><param-value>war</param-value></context-param>
  <context-param><param-name>replace</param-name><param-value>war</param-value></context-param>
  <servlet><servlet-name>test</servlet-name><servlet-class>ServletTomcatContextProbe</servlet-class></servlet>
  <servlet-mapping><servlet-name>test</servlet-name><url-pattern>/go/*</url-pattern></servlet-mapping>
  <session-config><cookie-config><name>APPID</name><path>/original</path></cookie-config></session-config>
</web-app>
XML
printf A > "$work/app/marker.txt"
mkdir -p "$work/app/assets/sub folder"
printf B > "$work/app/assets/sub folder/item.txt"
for relative in false true default; do
    if [[ $relative != default ]]; then
        cat > "$work/app/META-INF/context.xml" <<XML
<Context sendRedirectBody="$relative" contextGetResourceRequiresSlash="$relative" useRelativeRedirects="$relative" sessionCookieName="SITEID"
         sessionCookiePath="/site" sessionCookiePathUsesTrailingSlash="true"
         sessionCookieDomain="example.test" useHttpOnly="$relative" cookies="$([[ $relative == true ]] && echo false || echo true)">
  <Parameter name="keep" value="container" />
  <Parameter name="replace" value="container" override="false" />
  <Parameter name="extra" value="a&amp;b" />
</Context>
XML
    else
        rm "$work/app/META-INF/context.xml"
    fi
    jar cf "$work/$relative.war" -C "$work/app" .
    "$cli" wasm "$work/$relative.war" -o "$work/$relative.wasm"
    "$cli" wasm --wasi-http-component "$work/$relative.war" -o "$work/$relative.component.wasm"
    python3 tests/tomcat-context.py "$work" "$relative" "$work/server:$tomcat:$annotations" "$cli"
done
echo '<Context useRelativeRedirects="maybe"/>' > "$work/app/META-INF/context.xml"
jar cf "$work/bad.war" -C "$work/app" .
if "$cli" wasm "$work/bad.war" -o "$work/bad.wasm" >"$work/log" 2>&1; then
    echo "invalid boolean accepted" >&2
    exit 1
fi
grep -F "META-INF/context.xml: expected true or false for useRelativeRedirects" "$work/log"
