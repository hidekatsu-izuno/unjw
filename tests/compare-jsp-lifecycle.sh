#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}/org/apache/tomcat/embed
core=$repo/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar
jasper=${UNJW_JASPER:-$repo/tomcat-embed-jasper/11.0.27/tomcat-embed-jasper-11.0.27.jar}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=JspLifecycleProbe
source=tests/fixtures/$probe.java
sed 's/^import unjw.internal.HttpJspBase;/import org.apache.jasper.runtime.HttpJspBase;/' "$source" >"$work/$probe.java"
javac --release 17 -cp "$core:$jasper" -d "$work/ref" "$work/$probe.java"
"${UNJW_REFERENCE_JAVA:-java}" -cp "$work/ref:$core:$jasper" "$probe" >"$work/expected"
# Type information for javac only. The JAR contains just the concrete page
# and its config. Every base-class method must come from the runtime.
cat >"$work/HttpJspBase.java" <<'JAVA'
package unjw.internal;
public abstract class HttpJspBase extends jakarta.servlet.http.HttpServlet
        implements jakarta.servlet.jsp.HttpJspPage {}
JAVA
javac --release 17 -cp "$core:$jasper" -d "$work/classes" "$work/HttpJspBase.java" "$source"
(cd "$work/classes" && jar cfe "$work/page.jar" "$probe" "$probe"*.class)
"$cli" wasm --java-version 17 "$work/page.jar" -o "$work/page.wasm"
"$cli" run "$work/page.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS $probe"
