#!/usr/bin/env bash
# Compare a single binary WAR with an independent OpenJDK/Tomcat process.
set -euo pipefail
cd "$(dirname "$0")/.."
combined_el=false
resolver_probe=false
resolver_listener=DeferredResolver
if [[ ${1:-} == --jsp-reflective-resolver ]]; then
    resolver_listener=ReflectiveDeferredResolver
    set -- --jsp-resolver
fi
if [[ ${1:-} == --jsp-resolver ]]; then
    resolver_probe=true
    set -- --jsp-only
fi
getter_probe=false
setter_probe=false
if [[ ${1:-} == --jsp-setter ]]; then
    setter_probe=true
    set -- --jsp-only
fi
dispatch_probe=false
if [[ ${1:-} == --jsp-dispatch ]]; then
    dispatch_probe=true
    set -- --jsp-only
fi
if [[ ${1:-} == --jsp-getters ]]; then
    getter_probe=true
    set -- --jsp-only
fi
if [[ ${1:-} == --jsp-tags-el ]]; then
    combined_el=true
    set -- --jsp-tags
fi
measure_jsp=false
if [[ ${1:-} == --jsp-sizes ]]; then
    measure_jsp=true
    set -- --jsp-tags
fi
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
annotations="$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"
tomcat9=${UNJW_TOMCAT9:-$repo/org/apache/tomcat/embed/tomcat-embed-core/9.0.118/tomcat-embed-core-9.0.118.jar}
if [[ ${1:-} == --legacy-@(context-path|uploads|tempdir|ordered|api|security|listeners|listener-context|context-listener-failure|request-listener-failure|request-attribute-failure|scope-attribute-failure|session-binding-failure|filters|servlets|jsp-file|unavailable|async-access|tls-attributes|header-octets|date-headers|response-reset|writer-surrogates|session-cookie-order|fixed-length|default-mapping|event-source) ]]; then
    tomcat=$tomcat9
    annotations="$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
elif [[ ${1:-} == --servlet5-listener-context ]]; then
    tomcat=${UNJW_TOMCAT10_0:-$repo/org/apache/tomcat/embed/tomcat-embed-core/10.0.27/tomcat-embed-core-10.0.27.jar}
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/app/WEB-INF/classes" "$work/server" "$work/tomcat/webapps"
javac --release 17 -cp "$tomcat" -d "$work/server" tests/fixtures/ServletReferenceServer.java
if [[ ${1:-} == --tls-attributes || ${1:-} == --legacy-tls-attributes ]]; then
    probe=tests/fixtures/ServletTlsAttributesProbe.java
    if [[ $1 == --legacy-tls-attributes ]]; then
        sed 's/^import jakarta[.]/import javax./;s/"jakarta.servlet.request."/"javax.servlet.request."/;s/LEGACY = false/LEGACY = true/' \
            "$probe" >"$work/ServletTlsAttributesProbe.java"
        probe="$work/ServletTlsAttributesProbe.java"
    fi
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" "$probe"
    openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=127.0.0.1 \
        -addext subjectAltName=IP:127.0.0.1 -keyout "$work/key.pem" -out "$work/cert.pem" 2>"$work/openssl.log"
elif [[ ${1:-} == --distributable || ${1:-} == --local-session ||
      ${1:-} == --@(local|shared|excluded|complete)-fragment ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletDistributableProbe.java
    flag='<distributable/>'
    complete=false
    ordering=
    case $1 in
        --local-session) flag= ;;
        --complete-fragment) complete=true ;;
        --excluded-fragment) ordering='<absolute-ordering/>' ;;
    esac
    cat >"$work/app/WEB-INF/web.xml" <<XML
<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1" metadata-complete="$complete">
  $flag
  $ordering
  <servlet><servlet-name>session</servlet-name><servlet-class>ServletDistributableProbe</servlet-class></servlet>
  <servlet-mapping><servlet-name>session</servlet-name><url-pattern>/*</url-pattern></servlet-mapping>
</web-app>
XML
    if [[ $1 == *-fragment ]]; then
        mkdir -p "$work/app/WEB-INF/lib" "$work/fragment/META-INF"
        if [[ $1 != --shared-fragment ]]; then flag=; fi
        cat >"$work/fragment/META-INF/web-fragment.xml" <<XML
<web-fragment xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">$flag</web-fragment>
XML
        jar cf "$work/app/WEB-INF/lib/fragment.jar" -C "$work/fragment" .
    fi
elif [[ ${1:-} == --legacy-api || ${1:-} == --servlet-api ]]; then
    probe=ServletApiProbe
    if [[ $1 == --legacy-api ]]; then probe=ServletLegacyApiProbe; fi
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" "tests/fixtures/$probe.java"
elif [[ ${1:-} == --?(legacy-)@(header-octets|date-headers|response-reset|writer-surrogates|session-cookie-order|fixed-length) ]]; then
    ns=jakarta
    if [[ $1 == --legacy-* ]]; then ns=javax; fi
    probe=ServletHeaderOctetsProbe
    if [[ $1 == *date-headers ]]; then probe=ServletDateHeaderProbe; fi
    if [[ $1 == *response-reset ]]; then probe=ServletResponseResetProbe; fi
    if [[ $1 == *writer-surrogates ]]; then probe=ServletWriterSurrogateProbe; fi
    if [[ $1 == *session-cookie-order ]]; then probe=ServletSessionCookieOrderProbe; fi
    if [[ $1 == *fixed-length ]]; then probe=ServletFixedLengthProbe; fi
    sed "s/^import jakarta\./import $ns./" "tests/fixtures/$probe.java" >"$work/$probe.java"
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" "$work/$probe.java"
elif [[ ${1:-} == --@(lifecycle|lifecycle-complete|lifecycle-xml|legacy-lifecycle) ]]; then
    javac --release 17 -cp "$tomcat:$annotations" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletLifecycleProbe.java
    complete=false
    if [[ $1 == --lifecycle-complete ]]; then complete=true; fi
    sed "s/metadata-complete=\"false\"/metadata-complete=\"$complete\"/" \
        tests/fixtures/ServletLifecycleProbe.web.xml >"$work/app/WEB-INF/web.xml"
    if [[ $1 == --lifecycle-xml ]]; then
        sed -i '/<\/web-app>/d' "$work/app/WEB-INF/web.xml"
        cat >>"$work/app/WEB-INF/web.xml" <<'XML'
  <post-construct>
    <lifecycle-callback-class>ServletLifecycleProbe$Worker</lifecycle-callback-class>
    <lifecycle-callback-method>configure</lifecycle-callback-method>
  </post-construct>
  <pre-destroy>
    <lifecycle-callback-class>ServletLifecycleProbe$Worker</lifecycle-callback-class>
    <lifecycle-callback-method>cleanup</lifecycle-callback-method>
  </pre-destroy>
</web-app>
XML
    fi
elif [[ ${1:-} == --@(uploads|legacy-uploads) ]]; then
    probe=ServletUploadDirectoryProbe
    ns=jakarta
    if [[ $1 == --legacy-uploads ]]; then ns=javax; fi
    sed "s/^import jakarta[.]/import $ns./" "tests/fixtures/$probe.java" >"$work/$probe.java"
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" "$work/$probe.java"
    {
        echo '<web-app xmlns="http://xmlns.jcp.org/xml/ns/javaee" version="4.0">'
        mkdir -p "$work/external"
        for name in disk memory relative absolute external retry delete missing; do
            parameter=
            location=
            threshold=0
            case $name in
                memory) threshold=1024 ;;
                external)
                    location="<location>$work/external</location>"
                    parameter="<init-param><param-name>directory</param-name><param-value>$work/external</param-value></init-param>"
                    ;;
                relative) location='<location>uploads</location>' ;;
                missing) location='<location>absent</location>' ;;
            esac
            cat <<XML
  <servlet>
    <servlet-name>$name</servlet-name><servlet-class>$probe</servlet-class>
    $parameter
    <load-on-startup>1</load-on-startup>
    <multipart-config>$location<file-size-threshold>$threshold</file-size-threshold></multipart-config>
  </servlet>
  <servlet-mapping><servlet-name>$name</servlet-name><url-pattern>/$name</url-pattern></servlet-mapping>
XML
        done
        echo '</web-app>'
    } >"$work/app/WEB-INF/web.xml"
elif [[ ${1:-} == --@(tempdir|legacy-tempdir) ]]; then
    probe=ServletTempDirectoryProbe
    ns=jakarta
    if [[ $1 == --legacy-tempdir ]]; then ns=javax; fi
    sed "s/^import jakarta[.]/import $ns./" "tests/fixtures/$probe.java" >"$work/$probe.java"
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" "$work/$probe.java"
    cat >"$work/app/WEB-INF/web.xml" <<XML
<web-app xmlns="http://xmlns.jcp.org/xml/ns/javaee" version="4.0">
  <listener><listener-class>$probe\$Listener</listener-class></listener>
  <servlet><servlet-name>probe</servlet-name><servlet-class>$probe</servlet-class></servlet>
  <servlet-mapping><servlet-name>probe</servlet-name><url-pattern>/write</url-pattern><url-pattern>/read</url-pattern></servlet-mapping>
</web-app>
XML
elif [[ ${1:-} == --@(ordered|legacy-ordered|mixed-ordered) ]]; then
    probe=ServletOrderedLibrariesProbe
    ns=jakarta
    if [[ $1 == --legacy-ordered ]]; then ns=javax; fi
    sed "s/^import jakarta[.]/import $ns./" "tests/fixtures/$probe.java" >"$work/$probe.java"
    classes="$work/app/WEB-INF/classes"
    javac --release 17 -cp "$tomcat" -d "$classes" "$work/$probe.java"
    mkdir -p "$classes/META-INF/services" "$work/app/WEB-INF/lib"
    service="$ns.servlet.ServletContainerInitializer"
    echo "$probe\$Bootstrap" >"$classes/META-INF/services/$service"
    for name in Alpha Beta Excluded; do
        dir="$work/$name"
        mkdir -p "$dir/META-INF/services"
        mv "$classes/$probe\$$name.class" "$dir/"
        echo "$probe\$$name" >"$dir/META-INF/services/$service"
        cat >"$dir/META-INF/web-fragment.xml" <<XML
<web-fragment xmlns="http://xmlns.jcp.org/xml/ns/javaee" version="4.0">
  <name>$name</name>
  <context-param><param-name>$name</param-name><param-value>present</param-value></context-param>
</web-fragment>
XML
        jar cf "$work/app/WEB-INF/lib/$name.jar" -C "$dir" .
    done
    cat >"$work/app/WEB-INF/web.xml" <<XML
<web-app xmlns="http://xmlns.jcp.org/xml/ns/javaee" version="4.0">
  <absolute-ordering><name>Beta</name><name>Alpha</name></absolute-ordering>
  <listener><listener-class>$probe\$Listener</listener-class></listener>
  <servlet><servlet-name>probe</servlet-name><servlet-class>$probe</servlet-class></servlet>
  <servlet-mapping><servlet-name>probe</servlet-name><url-pattern>/ordered</url-pattern></servlet-mapping>
</web-app>
XML
elif [[ ${1:-} == --library-loader ]]; then
    classes="$work/app/WEB-INF/classes"
    lib="$work/app/WEB-INF/lib"
    mkdir -p "$lib"
    javac --release 17 -cp "$tomcat" -d "$classes" tests/fixtures/ServletLibraryLoaderProbe.java
    for name in App First Second Other; do
        cat >"$work/$name.java" <<JAVA
package payload;
public class $name {
    private static int count;
    static { count = 40; }
    public static String next() { return "$name:" + ++count; }
}
JAVA
        javac --release 17 -d "$work/$name" "$work/$name.java"
        echo "$name" >"$work/$name/$name.txt"
    done
    cp -R "$work/App/"* "$classes/"
    printf 'Implementation-Title: library-one\nSealed: true\n' >"$work/first.mf"
    jar cfm "$lib/first.jar" "$work/first.mf" -C "$work/First" .
    jar cf "$lib/second lib.jar" -C "$work/Second" .
    jar cf "$lib/other.jar" -C "$work/Other" .
elif [[ ${1:-} == --mime-types ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletMimeProbe.java
    cat >"$work/app/WEB-INF/web.xml" <<'XML'
<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">
  <mime-mapping><extension>csv</extension><mime-type>application/x-table</mime-type></mime-mapping>
  <mime-mapping><extension>wcdemo</extension><mime-type>application/x-demo</mime-type></mime-mapping>
</web-app>
XML
    for file in font.WOFF2 data.CSV site.wcdemo image.avif movie.mp4 download.unjwUnknown archive.gz app.mjs README.md guide.MARKDOWN config.yml photo.jxl; do
        echo content >"$work/app/$file"
    done
    mkdir -p "$work/app/WEB-INF/lib" "$work/lib/META-INF/resources"
    echo library >"$work/lib/META-INF/resources/library.ico"
    jar cf "$work/app/WEB-INF/lib/assets.jar" -C "$work/lib" .
elif [[ ${1:-} == --libraries ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletLibraryProbe.java
    mkdir -p "$work/app/WEB-INF/lib/sub" "$work/app/WEB-INF/lib-provided"
    names=(Direct Nested Upper Provided Other Second)
    paths=(lib/direct.jar lib/sub/nested.jar lib/upper.JAR lib-provided/provided.jar lib/other.zip lib/second.jar)
    for name in "${names[@]}"; do
        echo "public class $name {}" >"$work/$name.java"
    done
    javac --release 17 -d "$work/deps" "$work"/*.java
    assets="$work/Direct/META-INF/resources/assets"
    mkdir -p "$assets/merged" "$assets/blocked" "$work/app/assets/merged" "$work/app/assets/folder"
    echo root >"$work/app/assets/shared.txt"
    echo visible >"$work/app/assets/merged/root.txt"
    echo file >"$work/app/assets/blocked"
    echo root >"$work/app/assets/folder/only.txt"
    echo jar >"$assets/shared.txt"
    echo jar >"$assets/merged/library.txt"
    echo child >"$assets/blocked/child.txt"
    echo library >"$assets/folder"
    echo space >"$assets/a b.txt"
    echo plus >"$assets/a+b.txt"
    echo percent >"$assets/literal%20.txt"
    echo semi >"$assets/a;b.txt"
    echo hash >"$assets/a#b.txt"
    echo query >"$assets/a?b.txt"
    cp "$work/deps/Direct.class" "$assets/Direct.class"
    python3 tests/check-jar-blocks.py "$work/Direct"
    mkdir -p "$assets/tree/deep" "$work/app/assets/tree"
    echo deep >"$assets/tree/deep/leaf.txt"
    echo sibling >"$work/app/assets/tree0"
    echo before >"$assets/tree.txt"
    echo next >"$work/app/assets/tree/deep0"
    echo unicode >"$assets/tree/日本語.txt"
    for i in "${!names[@]}"; do
        name=${names[i]}
        mkdir -p "$work/$name/META-INF/resources"
        cp "$work/deps/$name.class" "$work/$name/"
        echo "$name" >"$work/$name/$name.txt"
        echo "web-$name" >"$work/$name/META-INF/resources/$name.txt"
        jar cf "$work/app/WEB-INF/${paths[i]}" -C "$work/$name" .
    done
elif [[ ${1:-} == --locales || ${1:-} == --standard-locales || ${1:-} == --locale-limits ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletRequestLocaleProbe.java
elif [[ ${1:-} == --parameters ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletParameterProbe.java
elif [[ ${1:-} == --async-access || ${1:-} == --legacy-async-access ]]; then
    source=tests/fixtures/ServletAsyncAccessProbe.java
    if [[ $1 == --legacy-async-access ]]; then
        sed 's/^import jakarta\.servlet/import javax.servlet/' "$source" >"$work/ServletAsyncAccessProbe.java"
        source="$work/ServletAsyncAccessProbe.java"
    fi
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" "$source"
elif [[ ${1:-} == --async-timeout ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletAsyncListenerProbe.java
elif [[ ${1:-} == --async-io-handoff ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletAsyncIoHandoffProbe.java
elif [[ ${1:-} == --unavailable || ${1:-} == --@(dynamic|legacy)-unavailable ]]; then
    classes="$work/app/WEB-INF/classes"
    source=tests/fixtures/ServletUnavailableProbe.java
    if [[ $1 != --unavailable ]]; then
        ns=jakarta
        if [[ $1 == --legacy-unavailable ]]; then ns=javax; fi
        sed -e '/^    @WebServlet/d' -e "s/^import jakarta\./import $ns./" "$source" >"$work/ServletUnavailableProbe.java"
        source="$work/ServletUnavailableProbe.java"
        mkdir -p "$classes/META-INF/services"
        echo 'ServletUnavailableProbe$Bootstrap' >"$classes/META-INF/services/$ns.servlet.ServletContainerInitializer"
    fi
    javac --release 17 -cp "$tomcat:$annotations" -d "$classes" "$source"
    cp tests/fixtures/ServletUnavailableProbe.web.xml "$work/app/WEB-INF/web.xml"
elif [[ ${1:-} == --@(dynamic|legacy)-@(listeners|listener-context|filters|servlets|jsp-file) ||
        ${1:-} == --@(startup-servlets|servlet5-listener-context|servlet5-on6-listener-context) ]]; then
    ns=jakarta
    if [[ $1 == --legacy-* ]]; then ns=javax; fi
    probe=ServletDynamicListenerProbe
    if [[ $1 == *-listener-context ]]; then probe=ServletListenerContextProbe; fi
    if [[ $1 == *-jsp-file ]]; then probe=ServletJspFileProbe; fi
    if [[ $1 == *-filters ]]; then probe=ServletDynamicFilterProbe; fi
    if [[ $1 == *-servlets ]]; then
        probe=ServletAddProbe
        echo asset >"$work/app/sample.txt"
    fi
    sed "s/^import jakarta\./import $ns./" "tests/fixtures/$probe.java" >"$work/$probe.java"
    classes="$work/app/WEB-INF/classes"
    javac --release 17 -cp "$tomcat:$annotations" -d "$classes" "$work/$probe.java"
    mkdir -p "$classes/META-INF/services"
    echo "$probe"'$Bootstrap' >"$classes/META-INF/services/$ns.servlet.ServletContainerInitializer"
    if [[ $1 != --startup-servlets ]]; then
        cp "tests/fixtures/$probe.web.xml" "$work/app/WEB-INF/web.xml"
    fi
    if [[ $1 == --legacy-listener-context ]]; then
        sed -i 's|https://jakarta.ee/xml/ns/jakartaee|http://xmlns.jcp.org/xml/ns/javaee|;s/version="6.1"/version="4.0"/' "$work/app/WEB-INF/web.xml"
    elif [[ $1 == --servlet5?(-on6)-listener-context ]]; then
        sed -i 's/version="6.1"/version="5.0"/' "$work/app/WEB-INF/web.xml"
    fi
elif [[ ${1:-} == --?(legacy-)context-listener-failure ]]; then
    probe=ServletContextListenerFailureProbe
    phase=${2:-shutdown}
    ns=jakarta
    if [[ $1 == --legacy-* ]]; then ns=javax; fi
    case $phase in
        shutdown|initialize) names=(First Last) ;;
        construct) names=(Broken AlsoBroken Last) ;;
        *) echo "Unknown listener failure phase: $phase" >&2; exit 2 ;;
    esac
    listeners=
    for name in "${names[@]}"; do
        listeners+="<listener><listener-class>$probe\$$name</listener-class></listener>"
    done
    sed "s/^import jakarta\./import $ns./" "tests/fixtures/$probe.java" >"$work/$probe.java"
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" "$work/$probe.java"
    services="$work/app/WEB-INF/classes/META-INF/services"
    mkdir -p "$services"
    echo "$probe"'$Bootstrap' >"$services/$ns.servlet.ServletContainerInitializer"
    sed "s/PHASE/$phase/;s|LISTENERS|$listeners|" "tests/fixtures/$probe.web.xml" >"$work/app/WEB-INF/web.xml"
    if [[ $ns == javax ]]; then
        sed -i 's|https://jakarta.ee/xml/ns/jakartaee|http://xmlns.jcp.org/xml/ns/javaee|;s/version="6.1"/version="4.0"/' "$work/app/WEB-INF/web.xml"
    fi
elif [[ ${1:-} == --?(legacy-)request-@(listener|attribute)-failure ||
        ${1:-} == --?(legacy-)@(scope-attribute-failure|session-binding-failure) ]]; then
    probe=ServletRequestListenerFailureProbe
    if [[ $1 == *-attribute-failure ]]; then probe=ServletRequestAttributeFailureProbe; fi
    if [[ $1 == *-scope-attribute-failure ]]; then probe=ServletScopeAttributeFailureProbe; fi
    if [[ $1 == *-session-binding-failure ]]; then probe=ServletSessionBindingFailureProbe; fi
    ns=jakarta
    if [[ $1 == --legacy-* ]]; then ns=javax; fi
    sed "s/^import jakarta\./import $ns./" "tests/fixtures/$probe.java" >"$work/$probe.java"
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" "$work/$probe.java"
    if [[ $1 == *-attribute-failure ]]; then
        services="$work/app/WEB-INF/classes/META-INF/services"
        mkdir -p "$services"
        echo "$probe"'$Bootstrap' >"$services/$ns.servlet.ServletContainerInitializer"
    fi
    cp "tests/fixtures/$probe.web.xml" "$work/app/WEB-INF/web.xml"
    if [[ $ns == javax ]]; then
        sed -i 's|https://jakarta.ee/xml/ns/jakartaee|http://xmlns.jcp.org/xml/ns/javaee|;s/version="6.1"/version="4.0"/' "$work/app/WEB-INF/web.xml"
    fi
elif [[ ${1:-} == --dynamic-security || ${1:-} == --legacy-security ]]; then
    ns=jakarta
    if [[ $1 == --legacy-security ]]; then ns=javax; fi
    sed "s/^import jakarta\./import $ns./" tests/fixtures/ServletDynamicSecurityProbe.java >"$work/ServletDynamicSecurityProbe.java"
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" "$work/ServletDynamicSecurityProbe.java"
    cp tests/fixtures/ServletDynamicSecurityProbe.web.xml "$work/app/WEB-INF/web.xml"
elif [[ ${1:-} == --declare-roles || ${1:-} == --legacy-roles ]]; then
    javac --release 17 -cp "$tomcat:$annotations" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletDeclareRolesProbe.java
    cp tests/fixtures/ServletDeclareRolesProbe.web.xml "$work/app/WEB-INF/web.xml"
elif [[ ${1:-} == --jsp-pages || ${1:-} == --jsp-script || ${1:-} == --jsp-tags || ${1:-} == --jsp-only || ${1:-} == --jsp-el || ${1:-} == --jsp-jstl-api ]]; then
    jasper=${UNJW_JASPER:-$repo/org/apache/tomcat/embed/tomcat-embed-jasper/11.0.27/tomcat-embed-jasper-11.0.27.jar}
    ecj=${UNJW_ECJ:-$repo/org/eclipse/jdt/ecj/3.46.100/ecj-3.46.100.jar}
    el="$repo/org/apache/tomcat/embed/tomcat-embed-el/11.0.27/tomcat-embed-el-11.0.27.jar"
    annotations="$annotations:$jasper:$el:$ecj"
    mkdir -p "$work/app/WEB-INF/parts"
    cat >"$work/app/WEB-INF/parts/banner.jspf" <<'JSP'
<%@ page pageEncoding="UTF-8" %>こんにちは
JSP
    cat >"$work/app/context.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %>${initParam['site.name']}:${initParam.absent}:${applicationScope.missing}
${pageContext.request.method}:${pageContext.request.contextPath}:${pageContext.request.requestURI}:${pageContext.request.servletPath}:${pageContext.request.pathInfo}:${pageContext.request.queryString}
${'a}b'}:${"c}d"}:${'can\'t'}:${"a\"b"}:${'a\\b'}:${empty 'a}b'}:${param['q}x']}
JSP
    cat >"$work/app/hello.jsp" <<'JSP'
<%@ page pageEncoding="UTF-8" contentType="text/plain;charset=UTF-8" session="false" %><%@ include file="/WEB-INF/parts/banner.jspf" %>name=${param.name} / ${header['X-Test']}
${'a'}${"b"}:${true}:${false}:${null}:${-123}:${0}
${empty param.name}:${empty param.absent}:${empty header['X-Test']}:${empty initParam['site.name']}:${empty pageContext.request.pathInfo}
${not empty param.name}:${!empty param.absent}:${! empty header['X-Test']}:${empty null}:${not empty ''}:${empty 0}:${not empty false}
JSP
    cat >"$work/app/WEB-INF/view.jsp" <<'JSP'
<%@ page pageEncoding="UTF-8" contentType="text/plain;charset=UTF-8" session="false" %><%@ include file="parts/banner.jspf" %>${requestScope.title}:${param.name}:${applicationScope['site.title']}
JSP
    cat >"$work/app/report.jspx" <<'JSP'
<jsp:root xmlns:jsp="http://java.sun.com/JSP/Page" version="2.3"><jsp:directive.page contentType="text/plain;charset=UTF-8" session="false"/><jsp:text>XML &amp; ${param.name}</jsp:text></jsp:root>
JSP
    cp -R tests/fixtures/jsp-dispatch/. "$work/app/"
    cat >"$work/app/include.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %>prefix(<jsp:include page="/WEB-INF/view.jsp" flush="false"/>)suffix
JSP
    cat >"$work/app/send.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %>discard<jsp:forward page="${param.view}"/>unreachable
JSP
    mkdir -p "$work/library/META-INF/resources" "$work/app/WEB-INF/lib"
    cat >"$work/library/META-INF/resources/library.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ include file="/WEB-INF/parts/banner.jspf" %>library=${param.name}
JSP
    if [[ $1 == --jsp-tags || $1 == --jsp-script ]] || $getter_probe || $resolver_probe; then
        # The reference container supplies JSTL. Keep its API and implementation
        # off the application class path in the WAR consumed by both engines.
        api=${UNJW_TAGS_API:-$repo/jakarta/servlet/jsp/jstl/jakarta.servlet.jsp.jstl-api/3.0.2/jakarta.servlet.jsp.jstl-api-3.0.2.jar}
        tags=${UNJW_TAGS_IMPL:-$repo/org/glassfish/web/jakarta.servlet.jsp.jstl/3.0.1/jakarta.servlet.jsp.jstl-3.0.1.jar}
        annotations="$annotations:$api:$tags"
        if [[ $1 == --jsp-tags ]]; then
            # DriverManager checks driver visibility from its caller. Load the
            # reference SQL tags with the webapp's loader, outside the WAR.
            realpath -e "$tags" > "$work/reference-jstl.path"
        fi
    fi
    if [[ $1 == --jsp-tags ]]; then
        cat >"$work/app/flushParams.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="c" uri="jakarta.tags.core" %>before=<c:catch var="failure"><jsp:include page="/WEB-INF/arguments.jsp" flush="true"><jsp:param name="x" value="${1%0}"/></jsp:include></c:catch>caught=${not empty failure}:${pageContext.response.committed}
JSP
        cat >"$work/app/WEB-INF/decode.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="c" uri="jakarta.tags.core" %>raw=${pageContext.request.queryString}<c:catch var="failure">:${param.x}</c:catch>failed=${not empty failure}
JSP
        cp tests/fixtures/discardTransfer.jsp "$work/app/"
        cp tests/fixtures/functions.jsp tests/fixtures/conditions.jsp tests/fixtures/scopes.jsp tests/fixtures/capture.jsp tests/fixtures/iteration.jsp tests/fixtures/urls.jsp tests/fixtures/urlLatin.jsp tests/fixtures/urlSession.jsp tests/fixtures/catching.jsp tests/fixtures/logical.jsp tests/fixtures/comparisons.jsp tests/fixtures/arithmetic.jsp tests/fixtures/collections.jsp tests/fixtures/assignment.jsp tests/fixtures/lambdas.jsp tests/fixtures/closures.jsp tests/fixtures/dynamicScope.jsp tests/fixtures/composite.jsp tests/fixtures/tags.jspx tests/fixtures/legacyTags.jspx tests/fixtures/markup.jspx tests/fixtures/document.jspx tests/fixtures/element.jsp tests/fixtures/element.jspx tests/fixtures/namedDispatch.jsp tests/fixtures/namedDispatch.jspx tests/fixtures/requestEncoding.jsp tests/fixtures/requestEncoding.jspx tests/fixtures/setTimeZone.jsp tests/fixtures/setTimeZone.jspx tests/fixtures/parseDate.jsp tests/fixtures/parseDate.jspx tests/fixtures/numbers.jsp tests/fixtures/numbers.jspx tests/fixtures/cookies.jsp "$work/app/"
        mkdir -p "$work/app/WEB-INF/classes"
        cp tests/fixtures/JspMessages*.properties "$work/app/WEB-INF/classes/"
        cp tests/fixtures/formatLocale.jsp tests/fixtures/xmlTransform.jspx tests/fixtures/xmlTransform.jsp tests/fixtures/xmlTags.jsp tests/fixtures/xmlTags.jspx tests/fixtures/imports.jsp tests/fixtures/importTarget.jsp tests/fixtures/importSample.txt tests/fixtures/importRemote.jsp tests/fixtures/messages.jsp tests/fixtures/messages.jspx tests/fixtures/bundleLocale.jsp "$work/app/"
        cat >"$work/app/current.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="c" uri="jakarta.tags.core" %><%@ taglib prefix="f" uri="jakarta.tags.functions" %><c:out value="${param.x}" default="absent"/>|${f:escapeXml(param.x)}
JSP
        cat >"$work/app/WEB-INF/parts/tags.jspf" <<'JSP'
<%@ taglib prefix="core" uri="http://java.sun.com/jsp/jstl/core" %><%@ taglib prefix="fn" uri="http://java.sun.com/jsp/jstl/functions" %>
JSP
        cat >"$work/app/tags.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ include file="WEB-INF/parts/tags.jspf" %><core:out value="${param.x}" default="absent"/>|${fn:escapeXml(param.x)}|<core:out value="${param.x}" escapeXml="false"/>
<core:out value="${param.x}">  fallback  </core:out>|<core:out value="${requestScope.missing}" default="${param.x}"/>|<core:out value="${null}" default="&missing"/>|<core:out value="a/>b"/>
JSP
    fi
    jar cf "$work/app/WEB-INF/lib/pages.jar" -C "$work/library" .
    printf 'start:' >"$work/app/WEB-INF/start.jspf"
    printf ':end' >"$work/app/WEB-INF/end.jspf"
    mkdir -p "$work/app/welcome"
    cp "$work/app/hello.jsp" "$work/app/welcome/index.jsp"
    printf 'custom=${param.name}' >"$work/app/name.page"
    cat >"$work/app/WEB-INF/web.xml" <<'XML'
<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">
  <context-param><param-name>site.name</param-name><param-value>example</param-value></context-param>
  <jsp-config><jsp-property-group>
    <url-pattern>*.page</url-pattern>
    <page-encoding>UTF-8</page-encoding>
    <include-prelude>/WEB-INF/start.jspf</include-prelude>
    <include-coda>/WEB-INF/end.jspf</include-coda>
    <default-content-type>text/plain</default-content-type>
  </jsp-property-group>
  <jsp-property-group><url-pattern>/deferredGroup.jsp</url-pattern><deferred-syntax-allowed-as-literal>true</deferred-syntax-allowed-as-literal></jsp-property-group>
  <jsp-property-group><url-pattern>/writerGroup.jsp</url-pattern><buffer>2kb</buffer></jsp-property-group>
  </jsp-config>
  <welcome-file-list><welcome-file>index.jsp</welcome-file></welcome-file-list>
  <servlet><servlet-name>named</servlet-name><jsp-file>/WEB-INF/view.jsp</jsp-file></servlet>
  <servlet-mapping><servlet-name>named</servlet-name><url-pattern>/named</url-pattern></servlet-mapping>
XML
    if [[ $1 == --jsp-tags ]]; then
        javac --release 17 -encoding UTF-8 -cp "$tomcat:$api:$jasper:$el" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletPageObjects.java tests/fixtures/ServletPageContext.java tests/fixtures/PageFunctions.java tests/fixtures/PageBean.java tests/fixtures/PageBeanInputs.java tests/fixtures/PageGreeting.java tests/fixtures/PageRepeat.java tests/fixtures/PageClassic.java
        cp tests/fixtures/pageBeanDynamic.jsp tests/fixtures/pageBeanNamed.jsp tests/fixtures/pageBeanNamed.jspx tests/fixtures/pageBeanLocal.jsp tests/fixtures/pageBeanAll.jsp tests/fixtures/pageBean.jsp tests/fixtures/pageBean.jspx tests/fixtures/pageJava.jsp tests/fixtures/pageJava.jspx "$work/app/"
        cp -R tests/fixtures/jsp-files/. "$work/app/"
        cp tests/fixtures/pageFunctions.tld "$work/app/WEB-INF/"
        mkdir -p "$work/tags/META-INF" "$work/app/WEB-INF/lib"
        cp -R tests/fixtures/jsp-library/. "$work/tags/"
        sed -e 's|urn:unjw:functions|urn:unjw:jar|' -e 's|<name>chip</name><path>/WEB-INF/tags/badge.tagx|<name>frame</name><path>/META-INF/tags/frame.tag|' tests/fixtures/pageFunctions.tld >"$work/tags/META-INF/taglib.tld"
        jar cf "$work/app/WEB-INF/lib/page-tags.jar" -C "$work/tags" META-INF
        cp tests/fixtures/pageFunctions.jsp tests/fixtures/pageFunctions.jspx tests/fixtures/pageArchive.jsp tests/fixtures/pageTypes.jsp \
            tests/fixtures/pageTag.jsp tests/fixtures/pageTag.jspx tests/fixtures/pageRepeat.jsp \
            tests/fixtures/pageDynamic.jsp tests/fixtures/pageDynamic.jspx tests/fixtures/pageDynamicCapture.jsp \
            tests/fixtures/pageClassic.jsp tests/fixtures/pageFragmentError.jsp \
            tests/fixtures/pageNamed.jsp tests/fixtures/pageNamed.jspx "$work/app/"
        sed -i 's|<jsp-config>|<jsp-config><taglib><taglib-uri>urn:unjw:mapped</taglib-uri><taglib-location>/WEB-INF/pageFunctions.tld</taglib-location></taglib>|' "$work/app/WEB-INF/web.xml"
        cp tests/fixtures/pageApi.jsp tests/fixtures/sqlSource.jsp tests/fixtures/xmlFilter.jsp tests/fixtures/sqlTransaction.jsp tests/fixtures/sqlQuery.jsp tests/fixtures/sqlUpdate.jsp tests/fixtures/objects.jsp tests/fixtures/loopStatus.jsp tests/fixtures/formatDate.jsp tests/fixtures/formatDate.jspx "$work/app/WEB-INF/"
        cat >>"$work/app/WEB-INF/web.xml" <<'XML'
  <servlet><servlet-name>objects</servlet-name><servlet-class>ServletPageObjects</servlet-class></servlet>
  <servlet-mapping><servlet-name>objects</servlet-name><url-pattern>/objects</url-pattern></servlet-mapping>
XML
    fi
    if [[ $1 == --jsp-jstl-api ]]; then
        api=${UNJW_TAGS_API:-$repo/jakarta/servlet/jsp/jstl/jakarta.servlet.jsp.jstl-api/3.0.2/jakarta.servlet.jsp.jstl-api-3.0.2.jar}
        # Only Tomcat and javac receive the API. The WAR contains user tags.
        annotations="$annotations:$api"
        javac --release 17 -encoding UTF-8 -cp "$tomcat:$api:$jasper:$el" -d "$work/app/WEB-INF/classes" tests/fixtures/JstlConfigProbe.java tests/fixtures/JstlLocaleProbe.java
        cp tests/fixtures/jstlLocale.properties "$work/app/WEB-INF/classes/"
        cat >>"$work/app/WEB-INF/web.xml" <<'XML'
  <context-param><param-name>fixture.jstl.config</param-name><param-value>default-value</param-value></context-param>
XML
        cat >"$work/app/WEB-INF/jstl-api.tld" <<'XML'
<taglib xmlns="https://jakarta.ee/xml/ns/jakartaee" version="3.0">
  <tlib-version>1.0</tlib-version><short-name>app</short-name><uri>urn:unjw:jstl-api</uri>
  <tag><name>config</name><tag-class>fixture.JstlConfigProbe</tag-class><body-content>empty</body-content></tag>
  <tag><name>locale</name><tag-class>fixture.JstlLocaleProbe</tag-class><body-content>empty</body-content></tag>
</taglib>
XML
        cat >"$work/app/jstlApi.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" %><%@ taglib prefix="app" uri="urn:unjw:jstl-api" %><app:config/>|<app:locale/>
JSP
    fi
    if $resolver_probe; then
        javac --release 17 -cp "$tomcat:$jasper:$el" -d "$work/app/WEB-INF/classes" \
            tests/fixtures/DeferredValues.java "tests/fixtures/$resolver_listener.java"
        echo "  <listener><listener-class>$resolver_listener</listener-class></listener>" >>"$work/app/WEB-INF/web.xml"
        cp tests/fixtures/deferred{Resolver,Input}.jsp "$work/app/"
    fi
    if [[ $1 == --jsp-el ]] || $combined_el; then
        javac --release 17 -encoding UTF-8 -cp "$tomcat:$jasper:$el" -d "$work/app/WEB-INF/classes" tests/fixtures/PageElTag.java tests/fixtures/PageBean.java tests/fixtures/JspFactoryServlet.java
        cat >>"$work/app/WEB-INF/web.xml" <<'XML'
  <servlet><servlet-name>factory</servlet-name><servlet-class>JspFactoryServlet</servlet-class></servlet>
  <servlet-mapping><servlet-name>factory</servlet-name><url-pattern>/factory</url-pattern></servlet-mapping>
XML
        cat >"$work/app/WEB-INF/page-el.tld" <<'XML'
<taglib xmlns="https://jakarta.ee/xml/ns/jakartaee" version="3.0">
  <tlib-version>1.0</tlib-version><short-name>pageel</short-name><uri>urn:unjw:page-el</uri>
  <tag><name>inspect</name><tag-class>fixture.PageElTag</tag-class><body-content>empty</body-content></tag>
</taglib>
XML
        cat >"$work/app/pageEl.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="app" uri="urn:unjw:page-el" %>before<app:inspect/>${param.el}<app:inspect/>after
JSP
    fi
    if $setter_probe; then
        javac --release 17 -cp "$tomcat:$jasper:$el" -d "$work/app/WEB-INF/classes" \
            tests/fixtures/PageBean.java tests/fixtures/PageClassic.java
        cp tests/fixtures/scriptClassic.tld "$work/app/WEB-INF/"
        python3 - "$work/app" <<'PYTHON'
from pathlib import Path
import sys
root = Path(sys.argv[1])
for count in (250, 251):
    page = '<%@ page contentType="text/plain;charset=UTF-8" session="false" %>'
    page += ''.join(f'<jsp:useBean id="item{i}" class="fixture.PageBean"/>' for i in range(count))
    page += '<% pageContext.removeAttribute("item0"); item0.setCount(42); %>'
    page += f'<%= item0.getCount() %>|<%= item{count-1}.getCount() %>'
    (root / f"beans{count}.jsp").write_text(page)
PYTHON
    fi
    if $setter_probe || [[ $1 == --jsp-script || $1 == --jsp-tags ]]; then
        cp tests/fixtures/scriptSetter.jsp tests/fixtures/scriptSetter.jspx "$work/app/"
        cp tests/fixtures/scriptElement.jsp tests/fixtures/scriptElement.jspx "$work/app/"
        cp tests/fixtures/scriptNamedBody.jsp tests/fixtures/scriptNamedBody.jspx tests/fixtures/scriptNamedTag.jsp "$work/app/"
        cp tests/fixtures/scriptNamedTag.tld "$work/app/WEB-INF/"
        cp tests/fixtures/scriptTagExpression.jsp tests/fixtures/scriptTagExpression.jspx "$work/app/"
        mkdir -p "$work/app/WEB-INF/tags"
        cp tests/fixtures/jsp-files/WEB-INF/tags/args.tag "$work/app/WEB-INF/tags/"
        cp tests/fixtures/scriptTagFile.jsp "$work/app/"
        cp tests/fixtures/scriptRaw.jsp tests/fixtures/scriptRaw.jspx "$work/app/"
        cp tests/fixtures/scriptRaw.tld "$work/app/WEB-INF/"
        cp tests/fixtures/jsp-files/WEB-INF/tags/verbatim.tag "$work/app/WEB-INF/tags/"
        javac --release 17 -cp "$tomcat:$jasper:$el" -d "$work/app/WEB-INF/classes" tests/fixtures/PageAttributeProbe.java
    fi
    if $dispatch_probe; then
        # One dynamic page plus N-1 dynamic parameters, with static arguments
        # interleaved. The target echoes the entire encoded query in order.
        python3 - "$work/app" <<'PYTHON'
from pathlib import Path
import sys
root = Path(sys.argv[1])
for count in (246, 247, 248, 300):
    tag = "forward" if count == 300 else "include"
    page = '<%@ page contentType="text/plain;charset=UTF-8" session="false" %>'
    page += '<% String target = "/WEB-INF/arguments.jsp"; int n = 0; %>'
    page += f'<jsp:{tag} page="<%= target %>">'
    page += '<jsp:param name="x" value="first"/>'
    page += '<jsp:param name="x" value="<%= ++n %>"/>' * (count - 2)
    page += '<jsp:param name="x" value="${param.q}"/>'
    page += f'</jsp:{tag}>|<%= n %>'
    (root / f"dispatch{count}.jsp").write_text(page)
PYTHON
    fi
    if $dispatch_probe || [[ $1 == --jsp-script || $1 == --jsp-tags ]]; then
        cp tests/fixtures/scriptDispatch.jsp tests/fixtures/scriptDispatch.jspx "$work/app/"
    fi
    if [[ $1 == --jsp-script || $1 == --jsp-tags ]]; then
        cp tests/fixtures/scriptActions.jsp tests/fixtures/scriptActions.jspx tests/fixtures/scriptTransfer.jsp tests/fixtures/scriptChoice.jsp tests/fixtures/scriptChoice.jspx tests/fixtures/scriptRange.jsp tests/fixtures/scriptItems.jsp tests/fixtures/scriptBean.jsp tests/fixtures/scriptClassic.jsp tests/fixtures/scriptDynamic.jspx tests/fixtures/scriptXml.jsp "$work/app/"
        cp tests/fixtures/scriptClassic.tld "$work/app/WEB-INF/"
        cp tests/fixtures/scriptNamedNamespace.jspx "$work/app/"
        cp tests/fixtures/deferred{Loop,Group,Literal,Script}.jsp "$work/app/"
        cp tests/fixtures/scriptUrlContext.jsp tests/fixtures/scriptCatch.jsp tests/fixtures/scriptCapture.jsp tests/fixtures/scriptReader.jsp "$work/app/"
        javac --release 17 -d "$work/app/WEB-INF/classes" tests/fixtures/ScriptIterator.java tests/fixtures/PageReader.java
        if [[ $1 == --jsp-script ]]; then
            mkdir -p "$work/app/WEB-INF/tags"
            cp tests/fixtures/jsp-files/WEB-INF/tags/extra.tag "$work/app/WEB-INF/tags/"
            cp tests/fixtures/pageBeanLocal.jsp tests/fixtures/iteration.jsp tests/fixtures/urls.jsp "$work/app/"
            javac --release 17 -cp "$tomcat:$jasper:$el" -d "$work/app/WEB-INF/classes" tests/fixtures/PageBean.java tests/fixtures/PageClassic.java tests/fixtures/IndependentElContext.java
        fi
    fi
    if $getter_probe; then
        javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletBeanAttributes.java
        mkdir "$work/contract"
        mv "$work/app/WEB-INF/classes/"'ServletBeanAttributes$Delivery.class' "$work/contract/"
        jar cf "$work/app/WEB-INF/lib/delivery.jar" -C "$work/contract" .
        cat >>"$work/app/WEB-INF/web.xml" <<'XML'
  <session-config><cookie-config>
    <name>GETTERID</name><domain>example.org</domain><path>/getter</path>
    <http-only>true</http-only><secure>true</secure><max-age>123</max-age>
  </cookie-config><tracking-mode>COOKIE</tracking-mode></session-config>
  <servlet><servlet-name>bean-attributes</servlet-name><servlet-class>ServletBeanAttributes</servlet-class></servlet>
  <servlet-mapping><servlet-name>bean-attributes</servlet-name><url-pattern>/dynamicBeanGettersForward</url-pattern></servlet-mapping>
XML
        cat >"$work/app/WEB-INF/bean-attributes.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" %><%@ taglib prefix="c" uri="jakarta.tags.core" %>scopes=${payload[param.key]}:${requestScope.payload[param.key]}:${sessionScope.payload[param.key]}:${applicationScope.payload[param.key]}
<c:set var="copy" value="${requestScope.payload}"/><c:set target="${copy}" property="${param.key}" value="updated"/>change=${payload[param.key]}
local=${requestScope.fromLocal[param.local]}:${direct[param.direct]}
branch=${requestScope.conditional[param.branch]}:${switched[param.branch]}
typed=${typed[param.route]}
sources=${viaConstructor[param.source]}:${viaHelper[param.source]}
passed=${forwardedFirst[param.origin]}:${forwardedSecond[param.origin]}
relay=${chained[param.way]}:${recursive[param.way]}:${nested[param.way]}
factory=${produced[param.marker]}:${fallback[param.marker]}:${dispatched[param.marker]}:<c:set target="${produced}" property="${param.marker}" value="changed"/>${produced[param.marker]}
named=${primary[param.named]}:${secondary[param.named]}:${recovery[param.caught]}:${passed[param.passed]}
JSP
        cat >"$work/app/WEB-INF/computed.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="c" uri="jakarta.tags.core" %><c:set var="reads" value="${0}"/>
read=${requestScope[(reads=reads+1;param.slot)][param.field]}:${reads}:${requestScope.selected[param.field]}:${requestScope[param.other][param.field]}
<c:set target="${requestScope[param.slot]}" property="${param.field}" value="after"/>write=${requestScope[param.slot][param.field]}
alias=${pageScope[param.slot] = pageContext.request; pageScope[param.slot][param.method]}
JSP
        # The bean and the unrelated same-name getters live in dependency JARs.
        javac --release 17 -d "$work/beans" tests/fixtures/PageGetterRoot.java
        jar cf "$work/app/WEB-INF/lib/beans.jar" -C "$work/beans" .
        cat >"$work/app/dynamicBeanGetters.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="c" uri="jakarta.tags.core" %><jsp:useBean id="root" class="fixture.PageGetterRoot"/>child=${root.child[param.field]}:${pageScope.root.child[param.field]}
next=${root.child.next[param.prop]}
<c:set target="${root}" property="alternate" value="${param.alt == 'yes'}"/>choice=${root.choice[param.dynamic]}:${root.holder.item[param.dynamic]}
built=${root.built[param.side]}
fields=${root.inherited[param.loc]}:${root.shadow[param.loc]}:${root.global[param.loc]}
stored=${root.stored[param.prop]}:<c:set target="${root.stored}" property="${param.prop}" value="changed"/>${root.stored[param.prop]}
JSP
        cat >"$work/app/dynamicBeanGettersChain.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="c" uri="jakarta.tags.core" %><jsp:useBean id="root" class="fixture.PageGetterRoot"/><c:set target="${root}" property="alternate" value="${param.alt == 'yes'}"/>
<c:set var="calls" value="${0}"/>chain=${root[(calls=calls+1;param.first)][(calls=calls+1;param.second)][(calls=calls+1;param.last)]}:${calls}
<c:set target="${root[param.store]}" property="${param.key}" value="changed"/>write=${root[param.store][param.key]}
condition=${root[param.alt == 'yes' ? 'choice' : 'built'][param.other]}
connection=${pageContext.request[param.conn][param.prop]}
JSP
        cat >"$work/app/dynamicBeanGettersAlias.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="c" uri="jakarta.tags.core" %><jsp:useBean id="root" class="fixture.PageGetterRoot"/><c:set target="${root}" property="alternate" value="${param.alt == 'yes'}"/>
<c:set var="saved" scope="request" value="${root.holder}"/><c:set var="saved" value="${root.choice}"/>
alias=${saved[param.dynamic]}:${requestScope.saved.item[param.dynamic]}
assignment=${chosen = root.choice; chosen[param.dynamic]}:${pageScope.item = root.holder.item; pageScope.item[param.dynamic]}
selection=${(param.alt == 'yes' ? root.choice : root.holder.item)[param.dynamic]}
servlet=${req = pageContext.request; req[param.requestName]}
JSP
        cat >"$work/app/getters.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><jsp:useBean id="root" class="fixture.PageGetterRoot"/>${root.child.name}:${root.child.value}:${root.child.active}:${root.child.next.name}:${missing.constantPool}
JSP
        cp tests/fixtures/contextGetters.jsp tests/fixtures/requestGetters.jsp tests/fixtures/mappingGetters.jsp tests/fixtures/dynamicServletGetters.jsp "$work/app/"
        cat >"$work/app/loopGetters.jsp" <<'JSP'
<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="c" uri="jakarta.tags.core" %><jsp:useBean id="root" class="fixture.PageGetterRoot"/><c:forEach items="${root.rows}" var="row">${row.key}=${row.value}/${row['value']};</c:forEach>
JSP
    fi
    if [[ $1 == --jsp-pages ]]; then
        javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletPageController.java
        cat >>"$work/app/WEB-INF/web.xml" <<'XML'
  <servlet><servlet-name>mvc</servlet-name><servlet-class>ServletPageController</servlet-class></servlet>
  <servlet-mapping><servlet-name>mvc</servlet-name><url-pattern>/go</url-pattern><url-pattern>/embed</url-pattern></servlet-mapping>
XML
    fi
    echo '</web-app>' >>"$work/app/WEB-INF/web.xml"
elif [[ ${1:-} == --jsp-descriptor ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletJspDescriptorProbe.java
    cp tests/fixtures/ServletJspDescriptorProbe.web.xml "$work/app/WEB-INF/web.xml"
    mkdir -p "$work/app/WEB-INF/lib" "$work/fragment/META-INF"
    cat >"$work/fragment/META-INF/web-fragment.xml" <<'XML'
<web-fragment xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">
  <jsp-config>
    <jsp-property-group><url-pattern>*.jspx</url-pattern></jsp-property-group>
  </jsp-config>
</web-fragment>
XML
    jar cf "$work/app/WEB-INF/lib/config.jar" -C "$work/fragment" .
elif [[ ${1:-} == --@(context-path|context-utf8|legacy-context-path|legacy-context-utf8) ]]; then
    if [[ $1 != --legacy-context-path ]]; then
        javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletMountProbe.java
    fi
    printf 'static content' >"$work/app/example.txt"
    cat >"$work/app/WEB-INF/web.xml" <<'XML'
<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">
  <servlet><servlet-name>mount</servlet-name><servlet-class>ServletMountProbe</servlet-class>
    <load-on-startup>1</load-on-startup><async-supported>true</async-supported></servlet>
  <servlet-mapping><servlet-name>mount</servlet-name><url-pattern>/api/*</url-pattern></servlet-mapping>
  <servlet-mapping><servlet-name>mount</servlet-name><url-pattern>/other/*</url-pattern></servlet-mapping>
  <error-page><error-code>409</error-code><location>/api/failed</location></error-page>
</web-app>
XML
elif [[ ${1:-} == --context-lookup ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletContextLookupProbe.java
    cp tests/fixtures/ServletContextLookupProbe.web.xml "$work/app/WEB-INF/web.xml"
elif [[ ${1:-} == --@(default-mapping|legacy-default-mapping) ]]; then
    probe=tests/fixtures/ServletDefaultMappingProbe.java
    if [[ $1 == --legacy-default-mapping ]]; then
        sed 's/^import jakarta[.]/import javax./' "$probe" >"$work/ServletDefaultMappingProbe.java"
        probe="$work/ServletDefaultMappingProbe.java"
    fi
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" "$probe"
elif [[ ${1:-} == --default-missing ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletDefaultMissingProbe.java
    mkdir -p "$work/app/assets"
    printf 'present' >"$work/app/assets/present.txt"
    python3 -c 'import sys; sys.stdout.buffer.write(b"x" * 8191 + "😀日本語".encode() + b"y" * 8192)' >"$work/app/assets/writer.txt"
    cat >"$work/app/WEB-INF/web.xml" <<'XML'
<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">
  <error-page><error-code>404</error-code><location>/plain-error</location></error-page>
</web-app>
XML
elif [[ ${1:-} == --@(event-source|legacy-event-source) ]]; then
    probe=tests/fixtures/ServletEventSourceProbe.java
    if [[ $1 == --legacy-event-source ]]; then
        sed 's/^import jakarta[.]/import javax./' "$probe" >"$work/ServletEventSourceProbe.java"
        probe="$work/ServletEventSourceProbe.java"
    fi
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" "$probe"
elif [[ ${1:-} == --default-redispatch ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletDefaultRedispatchProbe.java
    mkdir -p "$work/app/target"
    printf 'present' >"$work/app/target/present.txt"
    cat >"$work/app/WEB-INF/web.xml" <<'XML'
<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">
  <error-page><error-code>404</error-code><location>/error</location></error-page>
  <error-page><error-code>409</error-code><location>/report/render</location></error-page>
  <error-page><error-code>403</error-code><location>/report/absent</location></error-page>
  <error-page><error-code>412</error-code><location>/report/wrapper</location></error-page>
</web-app>
XML
elif [[ ${1:-} == --reflection-adapters ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletReflectionAdapterProbe.java
elif [[ ${1:-} == --request-identity ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletRequestIdentityProbe.java
elif [[ ${1:-} == --http-methods ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletHttpMethodsProbe.java
elif [[ ${1:-} == --filter-bases ]]; then
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletFilterBaseProbe.java
    cp tests/fixtures/ServletFilterBaseProbe.web.xml "$work/app/WEB-INF/web.xml"
else
    javac --release 17 -cp "$tomcat" -d "$work/app/WEB-INF/classes" tests/fixtures/ServletCommittedErrorProbe.java
    cp tests/fixtures/ServletCommittedErrorProbe.web.xml "$work/app/WEB-INF/web.xml"
fi
jar cf "$work/app.war" -C "$work/app" .
if $measure_jsp; then
    UNJW_MEASURE_DIR="$work" cargo test --offline --locked --lib \
        size_profile::servlet_code_sizes -- --ignored --nocapture
    exit
fi
compare_war() {
    local war=$1
    shift
    local flags=(--java-version 25)
    if [[ ${1:-} == --legacy-roles ]]; then flags+=(--disable-javax-to-jakarta); fi
    local started=$SECONDS
    "$cli" wasm "${flags[@]}" "$war" -o "$work/app.wasm"
    if [[ ${1:-} == --libraries ]]; then
        python3 tests/check-jar-blocks.py "$work/Direct" "$work/app.wasm"
    fi
    if $getter_probe || [[ ${1:-} == --jsp-tags || ${1:-} == --jsp-el || ${1:-} == --jsp-jstl-api ]]; then
        printf 'JSP core Wasm %s bytes, compilation %ss\n' "$(wc -c <"$work/app.wasm")" "$((SECONDS - started))"
    fi
    # Fixed JSP references, including a WAR with an independent EL context,
    # must not pull in the large reflection tables of the full JSP suite.
    if { $getter_probe || [[ ${1:-} == --jsp-script ]]; } &&
            (( $(wc -c <"$work/app.wasm") >= 32 * 1024 * 1024 )); then
        echo "Unexpected dependency expansion for JSP getters or scripts" >&2
        exit 1
    fi
    if [[ ${1:-} == --dynamic-servlets || ${1:-} == --legacy-servlets ]]; then
        LC_ALL=C grep -aq $'unjw-archive-servletJWR\x01' "$work/app.wasm"
    fi
    "$cli" wasm "${flags[@]}" --wasi-http-component "$war" -o "$work/app.component.wasm"
    if [[ ${1:-} == --locale-limits ]]; then
        for count in 2 0 -1; do
            python3 tests/fixtures/compare_servlet.py "$work" "$work/server:$tomcat:$annotations" "$cli" --max-accept-languages "$count"
        done
    else
        python3 tests/fixtures/compare_servlet.py "$work" "$work/server:$tomcat:$annotations" "$cli" "$@"
    fi
}

if [[ ${1:-} == --legacy-@(context-path|context-utf8) ]]; then
    sed 's/jakarta\.servlet/javax.servlet/g' tests/fixtures/ServletMountProbe.java >"$work/ServletMountProbe.java"
    javac --release 17 -cp "$tomcat9" -d "$work/app/WEB-INF/classes" "$work/ServletMountProbe.java"
    sed -i 's|https://jakarta.ee/xml/ns/jakartaee|http://xmlns.jcp.org/xml/ns/javaee|;s/version="6.1"/version="4.0"/' "$work/app/WEB-INF/web.xml"
    if [[ $1 == --legacy-context-path ]]; then
        jar cf "$work/app.war" -C "$work/app" .
        compare_war "$work/app.war" --context-path
    else
        # Compare the remapped javax WAR with its Jakarta equivalent on Tomcat 11.
        # Tomcat 9 differs on encoded include paths and session URL rewriting.
        jar cf "$work/legacy.war" -C "$work/app" .
        compare_war "$work/legacy.war" --context-utf8
    fi
    exit 0
fi

if [[ ${1:-} == --mixed-ordered ]]; then
    # Tomcat uses its own API spelling. Exercise mixed keys against that same
    # behavior in unjw without changing the WAR used by the reference server.
    sed -i 's/WRITE_KEY = ServletContext.ORDERED_LIBS/WRITE_KEY = "javax.servlet.context.orderedLibs"/' "$work/$probe.java"
    javac --release 17 -cp "$tomcat" -d "$work/mixed" "$work/$probe.java"
    cp "$work/mixed/$probe.class" "$classes/"
    jar cf "$work/mixed.war" -C "$work/app" .
    compare_war "$work/mixed.war" --ordered
    exit 0
fi

if [[ ${1:-} == --legacy-lifecycle ]]; then
    legacy="$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
    servlet="$repo/javax/servlet/servlet-api/2.5/servlet-api-2.5.jar"
    sed 's/^import jakarta\./import javax./' tests/fixtures/ServletLifecycleProbe.java >"$work/ServletLifecycleProbe.java"
    javac --release 17 -cp "$servlet:$legacy" -d "$work/app/WEB-INF/classes" "$work/ServletLifecycleProbe.java"
    jar cf "$work/legacy.war" -C "$work/app" .
    compare_war "$work/legacy.war" --lifecycle
    exit 0
fi

if [[ ${1:-} == --legacy-roles ]]; then
    legacy="$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
    sed 's/^import jakarta.annotation.security/import javax.annotation.security/' \
        tests/fixtures/ServletDeclareRolesProbe.java >"$work/ServletDeclareRolesProbe.java"
    javac --release 17 -cp "$tomcat:$legacy" -d "$work/app/WEB-INF/classes" "$work/ServletDeclareRolesProbe.java"
    jar cf "$work/legacy.war" -C "$work/app" .
    # Compare remapping with Tomcat's Jakarta deployment, then disable
    # remapping and give both servers the same legacy annotations.
    compare_war "$work/legacy.war" --declare-roles
    mv "$work/legacy.war" "$work/app.war"
fi
compare_war "$work/app.war" "$@"
