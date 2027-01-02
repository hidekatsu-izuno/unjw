#!/usr/bin/env bash
# Compare BeanManager annotated types against Weld SE.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/app/WEB-INF/classes"
mkdir -p "$classes/META-INF"
probe=ServletCdiManagerTypeProbe
if [[ ${1:-} == --optional ]]; then probe=ServletCdiOptionalTypeProbe; fi
source="tests/fixtures/$probe.java"
if [[ ${1:-} == --pages ]]; then
    probe=ServletCdiTypePagesProbe
    source="$work/$probe.java"
    {
        cat <<'JAVA'
package probe;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.inject.spi.BeanManager;
import jakarta.inject.Inject;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.*;
import java.io.IOException;

@Dependent
@WebServlet("/")
public class ServletCdiTypePagesProbe extends HttpServlet {
    @Inject BeanManager manager;
    public static class Parent {
        public String inherited, second, third;
        public void setInherited(String value) { inherited = value; }
    }
JAVA
        for ((i=0; i<128; i++)); do
            echo "    public static class T$i extends Parent { public int value; public int get() { return value; } }"
        done
        echo '    public String result() { Class<?>[] types = {'
        for ((i=0; i<128; i++)); do echo "        T$i.class,"; done
        cat <<'JAVA'
        };
        for (int i = types.length - 1; i >= 0; i--) {
            var view = manager.createAnnotatedType(types[i]);
            if (view.getJavaClass() != types[i] || view.getFields().size() != 4
                    || view.getConstructors().size() != 1) throw new AssertionError(i);
            for (var field : view.getFields()) {
                if (field.getDeclaringType().getJavaClass() != types[i]) throw new AssertionError(i);
            }
            boolean found = false;
            for (var method : view.getMethods()) {
                if (!method.getJavaMember().getName().equals("setInherited")) continue;
                if (method.getJavaMember().getDeclaringClass() != Parent.class
                        || method.getDeclaringType().getJavaClass() != types[i]
                        || method.getParameters().get(0).getDeclaringCallable() != method)
                    throw new AssertionError(i);
                found = true;
            }
            if (!found) throw new AssertionError(i);
        }
        return "types " + types.length;
    }
    protected void doGet(HttpServletRequest req, HttpServletResponse res) throws IOException {
        res.getWriter().println(result());
    }
}
JAVA
    } >"$source"
fi
cat >"$work/Reference.java" <<JAVA
import org.jboss.weld.environment.se.Weld;
import probe.$probe;

class Reference {
    public static void main(String[] args) {
        try (var context = new Weld().initialize()) {
            var app = context.select($probe.class).get();
            System.out.println(app.result());
            System.out.println(app.result());
        }
    }
}
JAVA
javac --release 17 -cp "$tomcat:$weld" -d "$classes" "$source"
if [[ $probe == ServletCdiOptionalTypeProbe ]]; then
    mv "$classes/probe/$probe\$OptionalDependency.class" "$work/"
fi
javac --release 17 -cp "$classes:$tomcat:$weld" -d "$work/ref" "$work/Reference.java"
printf '%s\n' '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/reference" 2>"$work/weld.log" || {
    cat "$work/weld.log" >&2
    exit 1
}
if [[ $probe == ServletCdiManagerTypeProbe ]]; then
    diff -u - "$work/reference" <<'EXPECTED'
type closure fields methods constructors parameters
type closure fields methods constructors parameters
EXPECTED
elif [[ $probe == ServletCdiTypePagesProbe ]]; then
    printf 'types 128\ntypes 128\n' | diff -u - "$work/reference"
else
    missing='java.lang.ClassNotFoundException: probe.ServletCdiOptionalTypeProbe$OptionalDependency'
    expected="Present java.lang.TypeNotPresentException/$missing java.lang.NoClassDefFoundError/$missing Present"
    printf '%s\n' "$expected" "$expected" | diff -u - "$work/reference"
fi
jar cf "$work/manager-type.war" -C "$work/app" .
"$cli" wasm "$work/manager-type.war" -o "$work/manager-type.wasm" 2>"$work/compiler.log" || {
    cat "$work/compiler.log" >&2
    exit 1
}
UNJW_STARTUP_TIMEOUT=${UNJW_STARTUP_TIMEOUT:-600} UNJW_REQUEST_TIMEOUT=${UNJW_REQUEST_TIMEOUT:-600} \
python3 tests/fixtures/serve_injection.py "$cli" "$work/manager-type.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS CDI manager annotated types ($probe)"
