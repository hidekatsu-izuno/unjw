#!/usr/bin/env bash
# Exercise legacy servlet metadata with only Jakarta classes deployed.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
pid=
cleanup() {
    if [[ -n $pid ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" || true; fi
    rm -rf "$work"
}
trap cleanup EXIT
web="$work/WEB-INF"
mkdir -p "$web/classes/META-INF/services"
# The application uses the old marker in both the class hierarchy and the
# initializer annotation. Only the modern marker ships in the WAR.
echo 'package javax.example.extension; public interface Marker {}' >"$work/Marker.java"
cat >"$work/Endpoint.java" <<'JAVA'
package jakarta.example.extension;
import jakarta.servlet.*;
import jakarta.servlet.annotation.HandlesTypes;
import jakarta.servlet.http.*;
import java.util.Set;
public class Endpoint extends HttpServlet implements javax.example.extension.Marker {
    private static boolean started;
    private boolean initialized;
    public void ready() { initialized = true; }
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws java.io.IOException {
        resp.getWriter().write("endpoint:" + started + ":" + initialized);
    }
    @HandlesTypes(javax.example.extension.Marker.class)
    public static class Startup implements ServletContainerInitializer {
        public void onStartup(Set<Class<?>> types, ServletContext context) {
            started = types != null && types.contains(Endpoint.class);
        }
    }
}
JAVA
javac --release 17 -cp "$api" -d "$work/compiled" "$work/Marker.java" "$work/Endpoint.java"
cp -r "$work/compiled/jakarta" "$web/classes/"
echo 'package jakarta.example.extension; public interface Marker {}' >"$work/Marker.java"
javac --release 17 -d "$web/classes" "$work/Marker.java"
legacy=javax.example.extension.Endpoint
echo "$legacy"\$Startup >"$web/classes/META-INF/services/javax.servlet.ServletContainerInitializer"
check_response() {
    "$cli" run --listen 127.0.0.1:0 "$work/app.wasm" >"$work/log" 2>&1 &
    pid=$!
    for ((i=0; i<900; i++)); do
        url=$(sed -n 's|.*Serving HTTP on \(http://127\.0\.0\.1:[0-9]*/\).*|\1|p' "$work/log")
        if [[ -n $url ]]; then break; fi
        kill -0 "$pid" 2>/dev/null || break
        sleep 0.1
    done
    if [[ -z $url ]] || ! body=$(curl --noproxy '*' -fsS --max-time 15 "$url") || [[ $body != "$1" ]]; then
        cat "$work/log" >&2
        echo "Expected $1, got ${body:-no response}" >&2
        exit 1
    fi
    kill "$pid"
    wait "$pid" || true
    pid=
}
jar cf "$work/app.war" -C "$work" WEB-INF
"$cli" wasm --servlet "$legacy" "$work/app.war" -o "$work/app.wasm"
check_response endpoint:true:false
cat >"$web/web.xml" <<XML
<web-app version="6.1">
  <servlet><servlet-name>demo</servlet-name><servlet-class>$legacy</servlet-class></servlet>
  <servlet-mapping><servlet-name>demo</servlet-name><url-pattern>/</url-pattern></servlet-mapping>
  <post-construct>
    <lifecycle-callback-class>$legacy</lifecycle-callback-class>
    <lifecycle-callback-method>ready</lifecycle-callback-method>
  </post-construct>
</web-app>
XML
jar cf "$work/app.war" -C "$work" WEB-INF
"$cli" wasm --wasi-http-component "$work/app.war" -o "$work/app.wasm"
check_response endpoint:true:true
if "$cli" wasm --disable-javax-to-jakarta "$work/app.war" -o "$work/off.wasm" >"$work/off.log" 2>&1; then
    echo 'Unexpected resolution of missing legacy servlet' >&2
    exit 1
fi
grep -Fq "$legacy" "$work/off.log" || grep -Fq "${legacy//.//}" "$work/off.log" || { cat "$work/off.log"; exit 1; }
echo 'PASS Jakarta WAR aliases (--servlet, initializer, web.xml, lifecycle, disabled)'
