#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
embed=$HOME/.m2/repository/org/apache/tomcat/embed
jasper=${UNJW_JASPER:-$embed/tomcat-embed-jasper/11.0.27/tomcat-embed-jasper-11.0.27.jar}
core=${UNJW_TOMCAT_CORE:-$embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# The reference adapter exists only on the OpenJDK classpath. The guest
# resolves the same constructor that generated JSP pages use at runtime.
cat > "$work/PageWriter.java" <<'JAVA'
package unjw.internal;
import java.io.*;
import java.lang.reflect.Proxy;
import jakarta.servlet.ServletResponse;
public class PageWriter extends org.apache.jasper.runtime.JspWriterImpl {
    public PageWriter(int size, boolean auto, Writer sink) {
        super((ServletResponse) Proxy.newProxyInstance(PageWriter.class.getClassLoader(),
              new Class<?>[]{ServletResponse.class}, (proxy, method, args) -> {
                  if (method.getName().equals("getWriter")) return new PrintWriter(sink);
                  throw new AssertionError(method);
              }), size, auto);
    }
}
JAVA
javac --release 17 -cp "$jasper:$core" -d "$work" "$work/PageWriter.java" tests/fixtures/JspBufferProbe.java
jar cfe "$work/app.jar" JspBufferProbe -C "$work" JspBufferProbe.class
"${UNJW_REFERENCE_JAVA:-java}" -Duser.language=en -cp "$jasper:$core:$work" JspBufferProbe > "$work/reference"
"$cli" wasm --java-version 17 "$work/app.jar" -o "$work/app.wasm"
"$cli" run "$work/app.wasm" > "$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS JspBufferProbe"
