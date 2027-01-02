#!/usr/bin/env bash
# Compare actual Weld classpath scanning with the equivalent Servlet deployment.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
web="$work/app/WEB-INF"
classes="$web/classes"
mkdir -p "$classes/META-INF" "$web/lib" "$work/ref"
cat >"$work/Discovery.java" <<'JAVA'
package probe;
import jakarta.enterprise.context.Dependent;
import jakarta.inject.Inject;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.*;
@Dependent @WebServlet("/*")
public class Discovery extends HttpServlet {
    public interface Service { String name(); }
    @Dependent @jakarta.enterprise.inject.Alternative
    public static class XmlOnly implements Service {
        public String name() { return "xml"; }
    }
    public static class Unannotated implements Service {
        public String name() { return "unannotated"; }
    }
    @Inject Service service;
    public String result() { return service.name(); }
    protected void doGet(HttpServletRequest request, HttpServletResponse response)
            throws java.io.IOException {
        response.getWriter().println(result());
    }
}
JAVA
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;
import probe.Discovery;
class Reference {
    public static void main(String[] args) {
        try (var weld = new Weld().initialize()) {
            System.out.println(weld.select(Discovery.class).get().result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" "$work/Discovery.java"
javac -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
for name in East West; do
    mkdir -p "$work/$name/META-INF"
    cat >"$work/$name.java" <<JAVA
package probe;
@jakarta.enterprise.context.Dependent
public class $name implements Discovery.Service {
    public String name() { return "$name"; }
}
JAVA
    javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/$name" "$work/$name.java"
done
descriptor() {
    printf '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.1" bean-discovery-mode="%s"/>\n' "$2" >"$1"
}
for selected in East West; do
    for name in East West; do
        mode=none
        if [[ $name == "$selected" ]]; then mode=annotated; fi
        descriptor "$work/$name/META-INF/beans.xml" "$mode"
        jar cf "$web/lib/$name.jar" -C "$work/$name" .
    done
    if [[ $selected == East ]]; then
        descriptor "$web/beans.xml" annotated
    else
        mv "$web/beans.xml" "$classes/META-INF/beans.xml"
        : >"$classes/META-INF/beans.xml"
    fi
    # Expose WEB-INF/classes as a bean archive to Weld SE.
    jar cf "$work/app.jar" -C "$classes" .
    if [[ -f $web/beans.xml ]]; then
        mkdir -p "$work/root/META-INF"
        cp "$web/beans.xml" "$work/root/META-INF/"
        jar uf "$work/app.jar" -C "$work/root" META-INF/beans.xml
    fi
    java -cp "$work/ref:$work/app.jar:$web/lib/*:$tomcat:$weld" Reference >"$work/expected"
    grep -Fxq "$selected" "$work/expected"
    if [[ $selected == East ]]; then
        # Weld SE implements CDI Full. Only give this entry to the Lite runtime,
        # where it must have the same effect as an empty descriptor.
        cat >"$web/beans.xml" <<'XML'
<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.1">
    <alternatives><class>probe.Discovery$XmlOnly</class></alternatives>
</beans>
XML
    fi
    jar cf "$work/app.war" -C "$work/app" .
    "$cli" wasm "$work/app.war" -o "$work/app.wasm"
    python3 tests/fixtures/serve_injection.py "$cli" "$work/app.wasm" / >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS bean discovery ($selected)"
done

# WEB-INF/beans.xml applies to application classes, independently of the JARs.
mv "$classes/META-INF/beans.xml" "$web/beans.xml"
descriptor "$web/beans.xml" none
cat >"$work/Local.java" <<'JAVA'
package probe;
@jakarta.enterprise.context.Dependent
public class Local implements Discovery.Service {
    public String name() { return "local"; }
}
JAVA
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$classes" "$work/Local.java"
jar cf "$work/app.war" -C "$work/app" .
"$cli" wasm --wasi-http-component "$work/app.war" -o "$work/component.wasm"
python3 tests/fixtures/serve_injection.py "$cli" "$work/component.wasm" / >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS excluded WEB-INF/classes with enabled library"

# CDI Lite rejects all, including when a library is not needed by the servlet.
descriptor "$work/East/META-INF/beans.xml" all
jar cf "$web/lib/East.jar" -C "$work/East" .
jar cf "$work/app.war" -C "$work/app" .
if "$cli" wasm "$work/app.war" -o "$work/app.wasm" 2>"$work/error"; then exit 1; fi
grep -F 'East.jar!/META-INF/beans.xml' "$work/error"
grep -F 'CDI Lite does not support bean-discovery-mode=all' "$work/error"
