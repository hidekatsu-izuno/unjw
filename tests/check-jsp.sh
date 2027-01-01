#!/usr/bin/env bash
# Build-time translation and diagnostics, with no Java or Servlet container.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/app/WEB-INF"
package() {
    python3 - "$work" <<'PY'
import pathlib, sys, zipfile
work = pathlib.Path(sys.argv[1])
with zipfile.ZipFile(work / "app.war", "w") as out:
    for path in sorted((work / "app").rglob("*")):
        if path.is_file():
            out.write(path, path.relative_to(work / "app"))
PY
}
reject() {
    package
    if "$cli" wasm "$work/app.war" -o "$work/app.wasm" >"$work/log" 2>&1; then
        echo "Unexpected success for $1" >&2
        exit 1
    fi
    grep -Fq "$1" "$work/log" || { cat "$work/log" >&2; exit 1; }
}
echo '<web-app version="6.1"/>' >"$work/app/WEB-INF/web.xml"
printf '%s\n' 'before' '#{param.name}' >"$work/app/index.jsp"
reject 'deferred expression in JSP template text'
cat >"$work/app/WEB-INF/web.xml" <<'XML'
<web-app version="6.1"><jsp-config><jsp-property-group>
<url-pattern>/index.jsp</url-pattern>
<error-on-undeclared-namespace>true</error-on-undeclared-namespace>
</jsp-property-group></jsp-config></web-app>
XML
printf '%s\n' '<%@ include file="WEB-INF/unknown.jspf" %>' >"$work/app/index.jsp"
printf '%s\n' 'before' '<missing-tag:out/>' >"$work/app/WEB-INF/unknown.jspf"
reject 'undeclared JSP namespace missing-tag'
grep -Fq '/WEB-INF/unknown.jspf:2' "$work/log"
printf '%s\n' '</missing:close>' >"$work/app/index.jsp"
reject 'undeclared JSP namespace missing'
# Only template tags belong to the strict namespace check.
cat >"$work/app/index.jsp" <<'JSP'
<%@ taglib prefix="c" uri="jakarta.tags.core" %>
<%-- <missing:comment/> --%>
${'<missing:literal/>'}
<c:out value="known"/>
<a href="https://example.org" xml:lang="en">ok</a>
JSP
echo '<unbound:allowed/>' >"$work/app/default.jsp"
package
"$cli" wasm "$work/app.war" -o "$work/app.wasm"
echo '<web-app version="6.1"/>' >"$work/app/WEB-INF/web.xml"
# Fixed deferred sources must not pull the general EL parser and bean
# introspection into a WAR. Compare like-for-like with the same CLI.
cat > "$work/app/index.jsp" <<'JSP'
<%@ taglib prefix="c" uri="jakarta.tags.core" %>
<% /* addELResolver is not called here. */ String note = "no ELResolver"; %>
<c:forEach items="${paramValues.q}" var="row">${row}</c:forEach>
<c:forTokens items="${param.q}" delims="," var="word">${word}</c:forTokens>
JSP
package
"$cli" wasm --java-version 25 "$work/app.war" -o "$work/ordinary.wasm"
sed -i 's/items="\${/items="#{/g' "$work/app/index.jsp"
package
"$cli" wasm --java-version 25 "$work/app.war" -o "$work/deferred.wasm"
ordinary=$(wc -c < "$work/ordinary.wasm")
deferred=$(wc -c < "$work/deferred.wasm")
if (( deferred > ordinary + 1048576 )); then
    echo "Unexpected fixed JSTL loop overhead ($ordinary -> $deferred bytes)" >&2
    exit 1
fi
sed -i 's/paramValues\.q/paramValues[param.key]/g; s/param\.q/param[param.key]/g' "$work/app/index.jsp"
package
"$cli" wasm --java-version 25 "$work/app.war" -o "$work/computed.wasm"
computed=$(wc -c < "$work/computed.wasm")
if (( computed > deferred + 1048576 )); then
    echo "Unexpected computed JSTL key overhead ($deferred -> $computed bytes)" >&2
    exit 1
fi
for content in scriptless empty; do
    sed "s@<body-content>JSP</body-content>@<body-content>$content</body-content>@" \
        tests/fixtures/scriptClassic.tld > "$work/app/WEB-INF/restricted.tld"
    echo '<%@ taglib prefix="app" uri="urn:unjw:script-classic" %><app:run mode="direct"><% int n = 1; %></app:run>' > "$work/app/index.jsp"
    reject 'unsupported JSP scripting inside a tag'
done
rm "$work/app/index.jsp"
dynamic_page() {
    printf '<jsp:root xmlns:jsp="http://java.sun.com/JSP/Page" xmlns:t="urn:unjw:script-classic" xmlns:a="urn:a" xmlns:b="urn:a" version="3.1">%s</jsp:root>' "$1" > "$work/app/index.jspx"
}
dynamic_page '<t:run a:mode="direct"/>'
reject 'missing run attribute mode'
dynamic_page '<t:run mode="direct"><jsp:attribute name="x:tag">x</jsp:attribute></t:run>'
reject 'unbound jsp:attribute prefix x'
dynamic_page '<t:run mode="direct" a:tag="x"><jsp:attribute name="b:tag">y</jsp:attribute></t:run>'
reject 'duplicate run attribute b:tag'
for rule in '<rtexprvalue>false</rtexprvalue>' '<fragment>true</fragment>'; do
    sed "s@<rtexprvalue>true</rtexprvalue>@$rule@" tests/fixtures/scriptClassic.tld > "$work/app/WEB-INF/restricted.tld"
    dynamic_page '<t:run><jsp:attribute name="mode"><jsp:expression>1</jsp:expression></jsp:attribute></t:run>'
    reject 'unsupported JSP scripting inside a tag'
done
rm "$work/app/index.jspx"
rm "$work/app/WEB-INF/restricted.tld"
for tag in formatNumber parseNumber parseDate; do
    echo '<%@ taglib prefix="fmt" uri="jakarta.tags.fmt" %><fmt:'"$tag"' value="1">2</fmt:'"$tag"'>' >"$work/app/index.jsp"
    reject 'unexpected formatting body with value'
done
for attr in doc xml; do
    echo '<%@ taglib prefix="x" uri="jakarta.tags.xml" %><x:parse var="doc" '"$attr"'="${param.xml}"><a/></x:parse>' >"$work/app/index.jsp"
    reject 'unexpected parse body with doc or xml'
done
echo '<%@ page info="first" %><%@ include file="WEB-INF/info.jspf" %>' >"$work/app/index.jsp"
echo '<%@ page info="second" %>' >"$work/app/WEB-INF/info.jspf"
reject 'conflicting page info'
echo '<%@ page buffer="none" autoFlush="false" %>' >"$work/app/index.jsp"
reject 'buffer=none requires autoFlush=true'
echo '<%@ page buffer="1mb" %>' >"$work/app/index.jsp"
reject 'invalid JSP buffer size'
echo '<%@ page buffer="2097152kb" %>' >"$work/app/index.jsp"
reject 'invalid JSP buffer size'
echo '<%@ page buffer="1kb" %><%@ page buffer="2kb" %>' >"$work/app/index.jsp"
reject 'conflicting JSP buffer'
echo '<%@ page autoFlush="false" %><%@ page autoFlush="true" %>' >"$work/app/index.jsp"
reject 'conflicting autoFlush'
echo '<%@ page errorPage="${param.page}" %>' >"$work/app/index.jsp"
reject 'expected static errorPage'
echo '<%@ page isErrorPage="true" %><%@ page isErrorPage="false" %>' >"$work/app/index.jsp"
reject 'conflicting isErrorPage'
# NEC extension 0x8740 exists in windows-31j only. The web label
# resolver treats both encodings as the same charset.
printf '<%%@ page pageEncoding="Shift_JIS" %%>\x87\x40' >"$work/app/index.jsp"
reject '/index.jsp: invalid Shift_JIS input'
printf '<%%@ page pageEncoding="windows-31j" %%>\x87\x40' >"$work/app/index.jsp"
package
"$cli" wasm "$work/app.war" -o "$work/app.wasm"
printf '<%%@ page pageEncoding="windows-1252" %%>\x81' >"$work/app/index.jsp"
reject '/index.jsp: invalid windows-1252 input'
cat >"$work/app/index.jsp" <<'JSP'
<%@ page pageEncoding="UTF-8" session="false" %>
<%@ include file="WEB-INF/part.jspf" %>
JSP
reject '/index.jsp:2: missing JSP resource /WEB-INF/part.jspf'
echo '<%@ include file="../index.jsp" %>' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:1: cyclic JSP include /index.jsp'
echo '<web-app version="6.1"><jsp-config><jsp-property-group><url-pattern>*.jsp</url-pattern><scripting-invalid>true</scripting-invalid></jsp-property-group></jsp-config></web-app>' >"$work/app/WEB-INF/web.xml"
printf 'line 1\nline 2\n<%%= 1 %%>\n' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:3: JSP scripting disabled'
echo '<jsp:element name="item"><jsp:attribute name="attr"><%= 1 %></jsp:attribute></jsp:element>' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:1: JSP scripting disabled'
echo '<jsp:element name="<%= request.getServletPath() %>"/>' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:1: JSP scripting disabled'
echo '<jsp:element name="x" data="<%= 1 %>"/>' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:1: JSP scripting disabled'
echo '<jsp:setProperty name="bean" property="count" value="<%= 1 %>"/>' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:1: JSP scripting disabled'
echo '<jsp:include page="<%= request.getServletPath() %>"/>' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:1: JSP scripting disabled'
echo '<jsp:forward page="/target"><jsp:param name="v" value="<%= 1 %>"/></jsp:forward>' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:1: JSP scripting disabled'
echo '<web-app version="6.1"/>' >"$work/app/WEB-INF/web.xml"
printf 'line 1\nline 2\n<%%= 1' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:3: unclosed JSP scripting element'
printf 'line 1\nline 2\n${unknown.foo..bar}\n' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:3: unsupported EL'
echo '<%@ include file="../../secret" %>' >"$work/app/WEB-INF/part.jspf"
reject 'include escapes document root'
echo '${items[1}' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:1: unbalanced EL expression'
echo '${items[]}' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:1: missing EL operand'
echo '${pageContext.request.unrecognized}' >"$work/app/WEB-INF/part.jspf"
reject '/WEB-INF/part.jspf:1: unsupported EL'
cat >"$work/app/WEB-INF/part.jspf" <<'JSP'
${"bad\q"}
JSP
reject '/WEB-INF/part.jspf:1: invalid EL escape'
cat >"$work/app/WEB-INF/part.jspf" <<'JSP'
${param['a' 'b']}
JSP
reject '/WEB-INF/part.jspf:1: unsupported EL string'
cat >"$work/app/WEB-INF/part.jspf" <<'JSP'
${"unterminated}
JSP
reject '/WEB-INF/part.jspf:1: unclosed EL expression'
echo '${param.x ? 1}' >"$work/app/WEB-INF/part.jspf"
reject "missing ':' in EL conditional"
echo '${param.x && }' >"$work/app/WEB-INF/part.jspf"
reject 'missing EL operand'
echo '${[1,]}' >"$work/app/WEB-INF/part.jspf"
reject 'missing EL operand'
echo '${{1:2,3}}' >"$work/app/WEB-INF/part.jspf"
reject 'mixed EL set and map entries'
echo '${{1,2:3}}' >"$work/app/WEB-INF/part.jspf"
reject 'mixed EL set and map entries'
echo '${{1:2:3}}' >"$work/app/WEB-INF/part.jspf"
reject 'multiple separators in EL map entry'
echo '${{1:[2,3]}' >"$work/app/WEB-INF/part.jspf"
reject 'unclosed EL expression'
echo '${1 = 2}' >"$work/app/WEB-INF/part.jspf"
reject 'unsupported EL assignment target'
echo '${param.x = 1}' >"$work/app/WEB-INF/part.jspf"
reject 'unsupported EL assignment target'
echo '${x = }' >"$work/app/WEB-INF/part.jspf"
reject 'missing EL operand'
echo '${x = 1; ; x}' >"$work/app/WEB-INF/part.jspf"
reject 'missing EL operand'
echo '${((a,3) -> a)(1,2)}' >"$work/app/WEB-INF/part.jspf"
reject 'invalid EL lambda parameter'
echo '${(x -> )(1)}' >"$work/app/WEB-INF/part.jspf"
reject 'missing EL operand'
echo '\${1+=2} ${1 += 2} ${1 != 2} ${1 >= 2} ${1 <= 2} ${1 == 2}' >"$work/app/WEB-INF/part.jspf"
package
"$cli" wasm "$work/app.war" -o "$work/app.wasm"
# Constant folding must still validate unreachable expressions.
echo '${false && items[]}' >"$work/app/WEB-INF/part.jspf"
reject 'missing EL operand'
echo '${true ? 1 : pageContext.request.unrecognized}' >"$work/app/WEB-INF/part.jspf"
reject 'unsupported EL'
echo '${param.x * }' >"$work/app/WEB-INF/part.jspf"
reject 'missing EL operand'
echo '${empty param.name}:${empty initParam.name}:${true}:${null}:${-123}' >"$work/app/WEB-INF/part.jspf"
package
"$cli" wasm "$work/app.war" -o "$work/app.wasm"
echo 'value=${param.x} ${empty param.x} ${not empty param.name} ${!empty header.test} ${empty null} ${true} ${null} ${-123} ${applicationScope.title} ${initParam.name} ${pageContext.request.method}'  >"$work/app/WEB-INF/part.jspf"
cat >>"$work/app/WEB-INF/part.jspf" <<'JSP'
${'a}b'}:${'can\'t'}:${"a\"b"}:${'a\\b'}:${empty 'a}b'}:${param['q}x']}
JSP
cat >"$work/app/tag.jsp" <<'JSP'
<%@ taglib prefix="c" uri="jakarta.tags.core" %><%@ taglib prefix="fn" uri="jakarta.tags.functions" %>
<c:out value="${param.x}" default="missing"/> ${fn:escapeXml(header.test)}
JSP
echo '<%@ taglib prefix="c" uri="jakarta.tags.core" %><c:out/>' >"$work/app/invalid.jsp"
reject 'missing JSTL action attributes'
echo '<%@ taglib prefix="c" uri="jakarta.tags.core" %><c:out value="x" bad="true"/>' >"$work/app/invalid.jsp"
reject 'unsupported JSTL out attribute'
echo '<%@ taglib prefix="c" uri="jakarta.tags.core" %><c:other value="x"/>' >"$work/app/invalid.jsp"
reject 'unsupported JSTL action c:other'
echo '<%@ taglib prefix="c" uri="jakarta.tags.core" %><%@ taglib prefix="c" uri="jakarta.tags.functions" %>' >"$work/app/invalid.jsp"
reject 'conflicting taglib prefix c'
echo '<%@ taglib prefix="fn" uri="jakarta.tags.functions" %>${fn:replace(param.x, "x")}' >"$work/app/invalid.jsp"
reject 'JSTL replace expects 3 arguments'
echo '<%@ taglib prefix="fn" uri="jakarta.tags.functions" %>${fn:split(param.x)}' >"$work/app/invalid.jsp"
reject 'JSTL split expects 2 arguments'
echo '<%@ taglib prefix="fn" uri="jakarta.tags.functions" %>${fn:trim(fn:trim(param.x)}' >"$work/app/invalid.jsp"
reject 'unbalanced EL expression'
reject_tag() {
    printf '<%%@ taglib prefix="c" uri="jakarta.tags.core" %%>\n%s\n' "$1" >"$work/app/invalid.jsp"
    reject "/invalid.jsp:2: $2"
}
cp tests/fixtures/pageFunctions.tld "$work/app/WEB-INF/"
reject_tag '<%@ taglib prefix="app" uri="/WEB-INF/pageFunctions.tld" %>${app:missing(1)}' 'TLD function missing expects 0 arguments'
reject_tag '<%@ taglib prefix="app" uri="/WEB-INF/pageFunctions.tld" %>${app:unknown()}' 'unknown TLD function unknown'
reject_tag '<%@ taglib prefix="app" uri="/WEB-INF/absent.tld" %>' 'missing JSP tag library /WEB-INF/absent.tld'
reject_tag '<%@ taglib prefix="app" uri="/WEB-INF/pageFunctions.tld" %><app:greet/>' 'missing greet attribute text'
reject_tag '<%@ taglib prefix="app" uri="/WEB-INF/pageFunctions.tld" %><app:greet text="x" bad="y"/>' 'unsupported greet attribute bad'
reject_tag '<%@ taglib prefix="app" uri="/WEB-INF/pageFunctions.tld" %><app:greet text="x">body</app:greet>' 'expected empty custom tag app:greet'
reject_tag '<%@ taglib prefix="app" uri="/WEB-INF/pageFunctions.tld" %><app:greet text="first"><jsp:attribute name="text">second</jsp:attribute></app:greet>' 'duplicate jsp:attribute text'
reject_tag '<%@ taglib prefix="app" uri="/WEB-INF/pageFunctions.tld" %><app:repeat><jsp:body>one</jsp:body>two</app:repeat>' 'unexpected content alongside jsp:attribute or jsp:body'
reject_tag '<%@ taglib prefix="app" uri="/WEB-INF/pageFunctions.tld" %><app:repeat><jsp:body/><jsp:attribute name="skip">true</jsp:attribute></app:repeat>' 'unexpected jsp:attribute after jsp:body'
cp -R tests/fixtures/jsp-files/WEB-INF/tags "$work/app/WEB-INF/"
reject_tag '<%@ taglib prefix="w" tagdir="/WEB-INF/tags" %><w:verbatim>value</w:verbatimExtra>' 'unclosed tagdependent body w:verbatim'
reject_tag '<%@ taglib prefix="w" tagdir="/WEB-INF/other" %>' 'invalid JSP tag directory'
reject_tag '<%@ taglib prefix="w" tagdir="/WEB-INF/tags" %><w:absent/>' 'missing tag file'
reject_tag '<%@ taglib prefix="w" tagdir="/WEB-INF/tags" %><w:card/>' 'missing card attribute label'
reject_tag '<%@ taglib prefix="w" tagdir="/WEB-INF/tags" %><w:badge name="x" extra="y"/>' 'unsupported badge attribute extra'
reject_tag '<jsp:doBody/>' 'unsupported JSP action doBody'
reject_tag '<%@ taglib prefix="w" tagdir="/WEB-INF/tags" %><w:panel title="text"/>' 'fragment title requires jsp:attribute'
reject_tag '<%@ taglib prefix="w" tagdir="/WEB-INF/tags" %><w:panel><jsp:attribute name="title"><%= 1 %></jsp:attribute></w:panel>' 'JSP fragment title must be scriptless'
reject_tag '<%@ taglib prefix="app" uri="/WEB-INF/pageFunctions.tld" %><app:repeat header="text"/>' 'fragment header requires jsp:attribute'
reject_tag '<%@ taglib prefix="w" tagdir="/WEB-INF/tags" %><w:vars key="${param.key}"/>' 'expected static attribute key'
reject_tag '<jsp:useBean class="fixture.PageBean"/>' 'missing jsp:useBean id'
reject_tag '<jsp:useBean id="item"/>' 'missing jsp:useBean class or type'
reject_tag '<jsp:useBean id="item" class="fixture.PageBean"/><jsp:useBean id="item" type="fixture.PageBean"/>' 'duplicate jsp:useBean id item'
reject_tag '<jsp:setProperty name="item" property="label" param="p" value="x"/>' 'unsupported jsp:setProperty attribute'
reject_tag '<jsp:setProperty name="item" property="label"><jsp:attribute name="param"/></jsp:setProperty>' 'expected jsp:attribute name value'
reject_tag '<jsp:setProperty name="item" property="label"><jsp:attribute name="value"/><jsp:attribute name="value"/></jsp:setProperty>' 'duplicate jsp:attribute value'
reject_tag '<jsp:setProperty name="item" property="label"><jsp:attribute name="value"/>mixed</jsp:setProperty>' 'unexpected JSP property body'
reject_tag '<jsp:setProperty name="item" property="label" param="q"><jsp:attribute name="value"/></jsp:setProperty>' 'jsp:setProperty cannot combine jsp:attribute with value or param'
reject_tag '<jsp:setProperty name="item" property="label" value="direct"><jsp:attribute name="value"/></jsp:setProperty>' 'jsp:setProperty cannot combine jsp:attribute with value or param'
reject_tag '<jsp:getProperty name="item" property="label">x</jsp:getProperty>' 'unexpected JSP property body'
reject_tag '<jsp:include page="/foo"><jsp:param name="a"/></jsp:include>' 'missing jsp:param value'
reject_tag '<jsp:include page="/foo"><jsp:param name="a" value="x"><jsp:attribute name="value">y</jsp:attribute></jsp:param></jsp:include>' 'duplicate jsp:attribute value'
reject_tag '<jsp:include page="/foo"><jsp:param name="a"><jsp:attribute name="value"/><jsp:attribute name="value"/></jsp:param></jsp:include>' 'duplicate jsp:attribute value'
reject_tag '<jsp:include page="/foo"><jsp:param value="x"><jsp:attribute name="name">${param.q}</jsp:attribute></jsp:param></jsp:include>' 'expected static jsp:param name'
reject_tag '<jsp:include page="/foo"><jsp:param name="x"><jsp:attribute name="other"/></jsp:param></jsp:include>' 'expected jsp:attribute name or value for jsp:param'
reject_tag '<jsp:include page="/foo"><jsp:param name="x" value="x">stray</jsp:param></jsp:include>' 'expected empty jsp:param'
reject_tag '<jsp:forward page="/foo"><jsp:param value="a"/></jsp:forward>' 'missing jsp:param name'
reject_tag '<jsp:include page="/foo"><jsp:param name="${param.key}" value="a"/></jsp:include>' 'expected static jsp:param name'
reject_tag '<jsp:forward page="/foo"><jsp:param name="a" value="a"/></jsp:include>' 'expected closing tag jsp:forward'
reject_tag '<jsp:include page="/foo"><%-- comment --%></jsp:include>' 'expected jsp:param'
reject_tag '<jsp:include page="/foo">bad</jsp:include>' 'expected jsp:param'
reject_tag '<jsp:include page="/x"><jsp:attribute name="page">/y</jsp:attribute></jsp:include>' 'duplicate jsp:attribute page'
reject_tag '<jsp:forward><jsp:attribute name="other">/x</jsp:attribute></jsp:forward>' 'expected jsp:attribute name page'
reject_tag '<jsp:include><jsp:attribute name="page">/x</jsp:attribute><jsp:param name="x" value="v"/></jsp:include>' 'expected jsp:body around jsp:param'
reject_tag '<jsp:forward page="/x"><jsp:body>stray</jsp:body></jsp:forward>' 'expected jsp:param in jsp:body'
reject_tag '<jsp:param name="a" value="b"/>' 'unsupported JSP action param'
reject_tag '<c:set var="bad" value="prefix-${param.x}:${param.y"/>' 'unclosed EL expression in attribute'
reject_tag '<c:set var="bad" value="prefix-${param.x}:${}"/>' 'missing EL operand'
reject_tag '<c:set scope="request" value="x"/>' 'missing JSTL var'
reject_tag '<c:remove var="x" scope="bogus"/>' 'invalid JSTL scope'
reject_tag '<c:set var="${param.name}" value="x"/>' 'expected static JSTL var'
reject_tag '<c:set var="x" value="y">z</c:set>' 'unexpected set body with value'
reject_tag '<c:remove var="x" value="z"/>' 'unsupported c:remove attribute'
reject_tag '<c:set var="x"><c:if test="true"></c:set>' 'expected closing tag c:if'
reject_tag '<c:out value="${null}"><c:out value="inner"/>' 'unclosed JSTL action c:out'
reject_tag '<c:out value="a" default="b"><c:set var="x"/></c:out>' 'unexpected out body with default'
reject_tag '<c:forEach begin="1" end="5" step="0"/>' 'invalid forEach step'
reject_tag '<c:forEach begin="-1" end="5"/>' 'invalid forEach begin'
reject_tag '<c:forTokens items="a,b"/>' 'missing forTokens delims'
reject_tag '<c:forEach begin="2"/>' 'numeric forEach requires begin and end'
reject_tag '<c:import url="/path"><c:if test="${true}"/></c:import>' 'only c:param is allowed'
reject_tag '<c:import/>' 'missing c:import url'
reject_tag '<c:import url="/path" varReader="in" var="out"/>' 'varReader cannot be combined'
reject_tag '<c:import url="/path" varReader="in" scope="session"/>' 'varReader cannot be combined'
reject_tag '<c:import url="/path" varReader="in"><c:param name="q"/></c:import>' 'param inside varReader import'
reject_tag '<c:param name="x"/>' 'c:param requires a URL or redirect'
reject_tag '<c:url value="/"><c:param value="x"/></c:url>' 'missing JSTL param name'
reject_tag '<c:redirect/>' 'missing c:redirect url'
reject_tag '<c:url var="x"/>' 'missing c:url value'
reject_tag '<c:catch scope="request"/>' 'unsupported c:catch attribute'
reject_tag '<c:catch var="${param.x}"/>' 'expected static JSTL var'
reject_tag '<c:set target="${settings}" value="a"/>' 'missing JSTL set property'
reject_tag '<c:set property="title" value="a"/>' 'missing JSTL set target'
reject_tag '<c:set var="x" target="${settings}" property="title"/>' 'unexpected var or scope with target'
reject_tag '<c:if>text</c:if>' 'missing c:if test'
reject_tag '<c:if test="true">' 'unclosed JSTL action c:if'
reject_tag '<c:when test="true">x</c:when>' 'c:when requires an enclosing choose'
reject_tag '<c:choose><c:otherwise/></c:choose>' 'otherwise requires a preceding when'
reject_tag '<c:choose><c:when test="false"/><c:otherwise/><c:when test="true"/></c:choose>' 'otherwise must be last'
reject_tag '<c:choose>stray<c:when test="true"/></c:choose>' 'unexpected content inside choose'
reject_tag '<c:if test="true"></c:choose>' 'expected closing tag c:if'
cp tests/fixtures/functions.jsp tests/fixtures/objects.jsp tests/fixtures/conditions.jsp tests/fixtures/scopes.jsp tests/fixtures/capture.jsp tests/fixtures/iteration.jsp tests/fixtures/urls.jsp tests/fixtures/urlLatin.jsp tests/fixtures/urlSession.jsp tests/fixtures/catching.jsp tests/fixtures/logical.jsp tests/fixtures/comparisons.jsp tests/fixtures/arithmetic.jsp tests/fixtures/collections.jsp tests/fixtures/assignment.jsp tests/fixtures/lambdas.jsp tests/fixtures/closures.jsp tests/fixtures/dynamicScope.jsp tests/fixtures/composite.jsp tests/fixtures/tags.jspx tests/fixtures/legacyTags.jspx tests/fixtures/markup.jspx tests/fixtures/document.jspx tests/fixtures/element.jsp tests/fixtures/element.jspx tests/fixtures/namedDispatch.jsp tests/fixtures/namedDispatch.jspx tests/fixtures/requestEncoding.jsp tests/fixtures/requestEncoding.jspx tests/fixtures/setTimeZone.jsp tests/fixtures/setTimeZone.jspx tests/fixtures/parseDate.jsp tests/fixtures/parseDate.jspx tests/fixtures/numbers.jsp tests/fixtures/numbers.jspx tests/fixtures/formatDate.jsp tests/fixtures/formatDate.jspx tests/fixtures/cookies.jsp "$work/app/"
mkdir -p "$work/app/WEB-INF/classes"
cp tests/fixtures/JspMessages*.properties "$work/app/WEB-INF/classes/"
cp tests/fixtures/sqlTransaction.jsp tests/fixtures/sqlQuery.jsp tests/fixtures/sqlUpdate.jsp tests/fixtures/xmlTransform.jspx tests/fixtures/xmlTransform.jsp tests/fixtures/xmlTags.jsp tests/fixtures/xmlTags.jspx tests/fixtures/imports.jsp tests/fixtures/importTarget.jsp tests/fixtures/importSample.txt tests/fixtures/importRemote.jsp tests/fixtures/messages.jsp tests/fixtures/messages.jspx tests/fixtures/bundleLocale.jsp tests/fixtures/loopStatus.jsp "$work/app/"
rm "$work/app/invalid.jsp"
reject_xml_tag() {
    printf '<jsp:root xmlns:jsp="http://java.sun.com/JSP/Page" xmlns:c="jakarta.tags.core" version="2.3">\n%s\n</jsp:root>' "$1" >"$work/app/invalid.jspx"
    reject "$2"
}
reject_xml_tag '<c:when test="${true}"/>' 'requires an enclosing choose'
reject_xml_tag '<c:if test="${true}"><c:remove/></c:if>' 'missing JSTL var'
reject_xml_tag '<c:out xmlns:f="jakarta.tags.functions" value="${f:trim(param.q)}"/><c:out value="${f:trim(param.q)}"/>' 'unsupported EL'
reject_xml_tag '<jsp:text><c:out value="text"/></jsp:text>' 'unexpected element inside jsp:text'
reject_xml_tag '<jsp:output doctype-root-element="html"/>' 'missing doctype-system'
reject_xml_tag '<jsp:output omit-xml-declaration="no"/><jsp:output omit-xml-declaration="yes"/>' 'conflicting omit-xml-declaration'
reject_xml_tag '<div><x:item xmlns:x="urn:jsptagdir:/WEB-INF/tags"/></div>' 'missing tag file'
reject_xml_tag '<p title="${param.q"/>' 'unclosed EL expression'
reject_xml_tag '<jsp:element/>' 'missing jsp:element name'
reject_xml_tag '<jsp:attribute name="x"/>' 'requires an enclosing jsp:element'
reject_xml_tag '<jsp:element name="b"><jsp:body/><jsp:body/></jsp:element>' 'unexpected jsp:body after jsp:body'
reject_xml_tag '<jsp:element name="b" a="x"><jsp:attribute name="a"/></jsp:element>' 'duplicate jsp:attribute'
reject_xml_tag '<jsp:element name="b"><jsp:attribute name="a"/>mixed</jsp:element>' 'unexpected content alongside'
reject_xml_tag '<s:setDataSource xmlns:s="jakarta.tags.sql"/>' 'expected url or dataSource'
reject_xml_tag '<s:setDataSource xmlns:s="jakarta.tags.sql" url="jdbc:test" dataSource="${db}"/>' 'dataSource cannot be combined'
reject_xml_tag '<s:transaction xmlns:s="jakarta.tags.sql"><s:update dataSource="${db}" sql="delete from t"/></s:transaction>' 'must use the enclosing connection'
reject_xml_tag '<s:query xmlns:s="jakarta.tags.sql"/>' 'missing sql:query var'
reject_xml_tag '<s:param xmlns:s="jakarta.tags.sql"/>' 'sql:param outside SQL statement'
reject_xml_tag '<x:transform xmlns:x="jakarta.tags.xml"/>' 'missing x:transform xslt'
reject_xml_tag '<x:param xmlns:x="jakarta.tags.xml" name="x"/>' 'x:param outside x:transform'
reject_xml_tag '<x:parse xmlns:x="jakarta.tags.xml" var="a" varDom="b"/>' 'parse cannot combine var and varDom'
reject_xml_tag '<x:parse xmlns:x="jakarta.tags.xml"/>' 'parse requires var or varDom'
reject_xml_tag '<x:out xmlns:x="jakarta.tags.xml"/>' 'missing x:out select'
reject_xml_tag '<x:out xmlns:x="jakarta.tags.xml" select="$bad:name"/>' 'unsupported XPath variable prefix'
reject_xml_tag '<x:forEach xmlns:x="jakarta.tags.xml" select="$doc/a" step="0"/>' 'invalid forEach step'
reject_xml_tag '<x:when xmlns:x="jakarta.tags.xml" select="true()"/>' 'requires an enclosing choose'
reject_xml_tag '<fmt:param xmlns:fmt="jakarta.tags.fmt" value="1"/>' 'fmt:param outside fmt:message'
reject_xml_tag '<fmt:bundle xmlns:fmt="jakarta.tags.fmt"/>' 'missing bundle basename'
reject_xml_tag '<fmt:setBundle xmlns:fmt="jakarta.tags.fmt" basename="labels">bad</fmt:setBundle>' 'unexpected setBundle body'
reject_xml_tag '<fmt:requestEncoding xmlns:fmt="jakarta.tags.fmt" invalid="true"/>' 'unsupported fmt:requestEncoding attribute'
reject_xml_tag '<fmt:requestEncoding xmlns:fmt="jakarta.tags.fmt">text</fmt:requestEncoding>' 'unexpected requestEncoding body'
reject_xml_tag '<fmt:set xmlns:fmt="jakarta.tags.fmt" var="x" value="a"/>' 'unsupported JSTL action fmt:set'
reject_xml_tag '<fmt:setTimeZone xmlns:fmt="jakarta.tags.fmt"/>' 'missing setTimeZone value'
reject_xml_tag '<fmt:setTimeZone xmlns:fmt="jakarta.tags.fmt" value="UTC" scope="bad"/>' 'invalid JSTL scope'
reject_xml_tag '<fmt:setTimeZone xmlns:fmt="jakarta.tags.fmt" value="UTC">bad</fmt:setTimeZone>' 'unexpected setTimeZone body'
reject_xml_tag '<fmt:formatDate xmlns:fmt="jakarta.tags.fmt"/>' 'missing formatDate value'
reject_xml_tag '<fmt:formatDate xmlns:fmt="jakarta.tags.fmt" value="${stamp}" type="bad"/>' 'invalid formatDate type'
reject_xml_tag '<fmt:formatDate xmlns:fmt="jakarta.tags.fmt" value="${stamp}" dateStyle="bad"/>' 'invalid formatDate style'
reject_xml_tag '<fmt:timeZone xmlns:fmt="jakarta.tags.fmt"/>' 'missing timeZone value'
reject_xml_tag '<fmt:setLocale xmlns:fmt="jakarta.tags.fmt"/>' 'missing setLocale value'
reject_xml_tag '<fmt:parseDate xmlns:fmt="jakarta.tags.fmt" var="date" scope="bad"/>' 'invalid JSTL scope'
reject_xml_tag '<fmt:formatNumber xmlns:fmt="jakarta.tags.fmt" type="bad"/>' 'invalid formatNumber type'
reject_xml_tag '<fmt:parseNumber xmlns:fmt="jakarta.tags.fmt" groupingUsed="true"/>' 'unsupported fmt:parseNumber attribute'
rm "$work/app/invalid.jspx"
cp -R tests/fixtures/jsp-dispatch/. "$work/app/"
# Each value fits CONSTANT_Utf8 but the folded query exceeds 65535 bytes.
{
    echo '<jsp:include page="/hello.jsp">'
    for ((i=0; i<3; i++)); do
        printf '<jsp:param name="large"><jsp:attribute name="value">%025000d</jsp:attribute></jsp:param>' "$i"
    done
    echo '</jsp:include>'
} >"$work/app/longQuery.jsp"
# A computed lookup inside a branch must not capture one argument per name.
{
    echo '<%@ taglib prefix="c" uri="jakarta.tags.core" %>'
    for ((i=0; i<260; i++)); do
        printf '<c:set var="v%d" value="%d"/>' "$i" "$i"
    done
    echo '${empty param.key ? pageScope.v259 : pageScope[param.key]}'
} >"$work/app/manyNames.jsp"
echo '${pageScope[param.key]}' >"$work/app/noNames.jsp"
# Composite attributes have flat evaluation even with many adjacent expressions.
{
    printf '%s' '<%@ taglib prefix="c" uri="jakarta.tags.core" %><c:out value="'
    for ((i=0; i<300; i++)); do printf '%s' '${param.x}'; done
    echo '"/>'
} >"$work/app/longAttribute.jsp"
# Link every supported pageContext getter, including properties whose
# values depend on a live server address, clock or container defaults.
cat >"$work/app/getters.jsp" <<'JSP'
${pageContext.request['method'] == null}
${pageContext.request['contextPath'] == null}
${pageContext.request['requestURI'] == null}
${pageContext.request['requestURL'] == null}
${pageContext.request['servletPath'] == null}
${pageContext.request['pathInfo'] == null}
${pageContext.request['queryString'] == null}
${pageContext.request['characterEncoding'] == null}
${pageContext.request['contentType'] == null}
${pageContext.request['contentLength'] == null}
${pageContext.request['contentLengthLong'] == null}
${pageContext.request['scheme'] == null}
${pageContext.request['protocol'] == null}
${pageContext.request['secure'] == null}
${pageContext.request['serverName'] == null}
${pageContext.request['serverPort'] == null}
${pageContext.request['remoteAddr'] == null}
${pageContext.request['remoteHost'] == null}
${pageContext.request['remotePort'] == null}
${pageContext.request['localAddr'] == null}
${pageContext.request['localName'] == null}
${pageContext.request['localPort'] == null}
${pageContext.request['remoteUser'] == null}
${pageContext.request['authType'] == null}
${pageContext.request['requestedSessionId'] == null}
${pageContext.request['requestedSessionIdValid'] == null}
${pageContext.request['requestedSessionIdFromCookie'] == null}
${pageContext.request['requestedSessionIdFromURL'] == null}
${pageContext.request['asyncSupported'] == null}
${pageContext.request['asyncStarted'] == null}
${pageContext.request['dispatcherType'] == null}
${pageContext.request['locale'] == null}
${pageContext.request['locales'] == null}
${pageContext.request['headerNames'] == null}
${pageContext.request['attributeNames'] == null}
${pageContext.request['parameterNames'] == null}
${pageContext.request['parameterMap'] == null}
${pageContext.request['cookies'] == null}
${pageContext.request['session'] == null}
${pageContext.request['servletContext'] == null}
${pageContext.response['status'] == null}
${pageContext.response['committed'] == null}
${pageContext.response['contentType'] == null}
${pageContext.response['characterEncoding'] == null}
${pageContext.response['bufferSize'] == null}
${pageContext.response['locale'] == null}
${pageContext.response['headerNames'] == null}
${pageContext.session['id'] == null}
${pageContext.session['creationTime'] == null}
${pageContext.session['lastAccessedTime'] == null}
${pageContext.session['maxInactiveInterval'] == null}
${pageContext.session['new'] == null}
${pageContext.session['attributeNames'] == null}
${pageContext.session['servletContext'] == null}
${pageContext.servletConfig['servletName'] == null}
${pageContext.servletConfig['initParameterNames'] == null}
${pageContext.servletConfig['servletContext'] == null}
${pageContext.servletContext['contextPath'] == null}
${pageContext.servletContext['servletContextName'] == null}
${pageContext.servletContext['virtualServerName'] == null}
${pageContext.servletContext['majorVersion'] == null}
${pageContext.servletContext['minorVersion'] == null}
${pageContext.servletContext['effectiveMajorVersion'] == null}
${pageContext.servletContext['effectiveMinorVersion'] == null}
${pageContext.servletContext['sessionTimeout'] == null}
${pageContext.servletContext['requestCharacterEncoding'] == null}
${pageContext.servletContext['responseCharacterEncoding'] == null}
${pageContext.servletContext['initParameterNames'] == null}
${pageContext.servletContext['attributeNames'] == null}
JSP
package
for version in 8 11 17 21 25; do
    "$cli" wasm --java-version "$version" "$work/app.war" -o "$work/app.wasm"
done
echo 'PASS JSP translation and diagnostics'
