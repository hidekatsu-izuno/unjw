#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=target/debug/unjw
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/app"
mkdir -p "$app/WEB-INF/classes"
cat >"$app/WEB-INF/named.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="sql" uri="jakarta.tags.sql" %><sql:setDataSource dataSource="jdbc/byClass" var="selected"/>${counts}/${selected eq expected}
JSP
cp="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar:$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"
javac --release 17 -cp "$cp" -d "$app/WEB-INF/classes" tests/fixtures/ServletDataSourceProbe.java
cat >"$work/base.xml" <<'XML'
<web-app>
  <data-source>
    <name>java:comp/env/jdbc/xml</name>
    <class-name>probe.ServletDataSourceProbe$Source</class-name>
    <url>jdbc:test</url><user>sample</user><password>fake=only</password>
    <login-timeout>12</login-timeout><transactional>false</transactional>
  </data-source>
  <resource-ref>
    <res-ref-name>jdbc/xml</res-ref-name>
    <res-type>javax.sql.DataSource</res-type>
    <injection-target>
      <injection-target-class>probe.ServletDataSourceProbe</injection-target-class>
      <injection-target-name>direct</injection-target-name>
    </injection-target>
  </resource-ref>
  <resource-ref><res-ref-name>jdbc/alias</res-ref-name><res-type>javax.sql.DataSource</res-type><lookup-name>java:comp/env/jdbc/xml</lookup-name></resource-ref>
</web-app>
XML
compile() {
    jar cf "$work/app.war" -C "$app" .
    "$cli" wasm "$work/app.war" -o "$work/app.wasm"
}
check_rejected() {
    local mode=$1 error=$2
    if compile >"$work/error" 2>&1 || grep -Fq 'fake=only' "$work/error"; then
        echo "Unexpected acceptance or credential disclosure ($mode)" >&2
        exit 1
    fi
    grep -Fq "$error" "$work/error" || { cat "$work/error"; exit 1; }
    echo "PASS $mode rejected"
}
check_sources() {
    cp "$work/base.xml" "$app/WEB-INF/web.xml"
    compile
    python3 tests/fixtures/serve_injection.py "$cli" "$work/app.wasm" >"$work/result"
    printf '1/4/true\n4/4/true\n' | diff -u - "$work/result"
    echo "PASS XML and annotated data sources, lazy initialization, identity and retry ($1)"
}
check_sources jakarta
# Compile this separately to keep the positive fixture independent of XA.
cat >"$work/Dual.java" <<'JAVA'
package probe;
interface ExtendedXA extends javax.sql.XADataSource {}
public class Dual extends ServletDataSourceProbe.Source implements ExtendedXA {
    public javax.sql.XAConnection getXAConnection() { throw new AssertionError(); }
    public javax.sql.XAConnection getXAConnection(String user, String password) { throw new AssertionError(); }
}
JAVA
javac --release 17 -cp "$cp:$app/WEB-INF/classes" -d "$app/WEB-INF/classes" "$work/Dual.java"
for mode in indirectXA xa transactional customTransaction isolationLevel setter alias direct; do
    case $mode in
        indirectXA) change='s|<class-name>.*</class-name>|<class-name>probe.Dual</class-name>|'; error='XA data-source jdbc/xml is unsupported' ;;
        xa) change='s|<class-name>.*</class-name>|<class-name>javax.sql.XADataSource</class-name>|'; error='XA data-source is unsupported' ;;
        transactional) change='s|>false<|>true<|'; error='unsupported data-source setting transactional' ;;
        customTransaction) change='s|</data-source>|<property><name>Transactional</name><value>true</value></property></data-source>|'; error='unsupported data-source setting transactional' ;;
        isolationLevel) change='s|</data-source>|<isolation-level>TRANSACTION_SERIALIZABLE</isolation-level></data-source>|'; error='unsupported data-source setting isolationLevel' ;;
        setter) change='s|>12<|>fake=only<|'; error='invalid data-source property loginTimeout' ;;
        direct) change='/^    <res-type>/s|javax.sql.DataSource|java.lang.String|'; error='incompatible resource-ref jdbc/xml' ;;
        alias) change='/jdbc\/alias/s|javax.sql.DataSource|java.lang.String|'; error='incompatible env-entry jdbc/alias' ;;
    esac
    sed "$change" "$work/base.xml" > "$app/WEB-INF/web.xml"
    check_rejected "$mode" "$error"
done

rm "$app/WEB-INF/classes/probe/"{Dual,ExtendedXA}.class
cp "$work/base.xml" "$app/WEB-INF/web.xml"
# The annotation default is true. Only an explicitly supplied true must fail.
for mode in transactional isolationLevel customTransaction xa; do
    case $mode in
        transactional) setting='transactional=true'; error='unsupported data-source setting transactional' ;;
        isolationLevel) setting='isolationLevel=Connection.TRANSACTION_SERIALIZABLE'; error='unsupported data-source setting isolationLevel' ;;
        customTransaction) setting='properties={"Transactional=true"}'; error='unsupported data-source setting transactional' ;;
        xa) setting='className="javax.sql.XADataSource"'; error='XA data-source is unsupported' ;;
    esac
    if [[ $mode != xa ]]; then setting='className="probe.ServletDataSourceProbe$Source", '"$setting"; fi
    cat >"$work/Invalid.java" <<JAVA
package probe;
import java.sql.Connection;
import jakarta.annotation.sql.DataSourceDefinition;
@DataSourceDefinition(name="jdbc/invalid", password="fake=only", $setting)
public class Invalid {}
JAVA
    javac --release 17 -cp "$cp" -d "$app/WEB-INF/classes" "$work/Invalid.java"
    check_rejected "annotation $mode" "$error"
done
rm "$app/WEB-INF/classes/probe/Invalid.class"
# Common Annotations 1.2 uses the explicit container rather than @Repeatable.
legacy="${UNJW_TOMCAT9:-$repo/org/apache/tomcat/embed/tomcat-embed-core/9.0.118/tomcat-embed-core-9.0.118.jar}"
legacy+=":$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
sed 's/jakarta\./javax./g' tests/fixtures/ServletDataSourceProbe.java >"$work/ServletDataSourceProbe.java"
javac --release 17 -cp "$legacy" -d "$app/WEB-INF/classes" "$work/ServletDataSourceProbe.java"
check_sources javax
