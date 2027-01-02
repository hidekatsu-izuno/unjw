"""Compare translation-time JSTL validators against Tomcat's JSP compiler."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile

repo = Path(os.environ.get("MAVEN_REPO_LOCAL", Path.home() / ".m2/repository"))
tomcat = repo / "org/apache/tomcat/embed"
jars = [
    Path(os.environ.get("UNJW_JASPER", tomcat / "tomcat-embed-jasper/11.0.27/tomcat-embed-jasper-11.0.27.jar")),
    Path(os.environ.get("UNJW_TAGS_API", repo / "jakarta/servlet/jsp/jstl/jakarta.servlet.jsp.jstl-api/3.0.2/jakarta.servlet.jsp.jstl-api-3.0.2.jar")),
    tomcat / "tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar",
    tomcat / "tomcat-embed-el/11.0.27/tomcat-embed-el-11.0.27.jar",
    repo / "jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar",
    repo / "org/apache/ant/ant/1.10.15/ant-1.10.15.jar",
    repo / "org/apache/ant/ant-launcher/1.10.15/ant-launcher-1.10.15.jar",
    repo / "org/eclipse/jdt/ecj/3.45.0/ecj-3.45.0.jar",
]
cli = os.environ.get("UNJW_CLI", "target/debug/unjw")
directive = '<%@ taglib prefix="v" uri="urn:validator" %>'
other = '<%@ taglib prefix="t" uri="urn:other" %>'
root = '<jsp:root xmlns:jsp="http://java.sun.com/JSP/Page" xmlns:v="urn:validator" version="3.1">'
alias = root.replace(' version=', ' xmlns:j="http://java.sun.com/JSP/Page" version=')
cases = [
    ("plain", True, directive + '<%-- <%= 1 %> --%>${1+1}', {}),
    ("declaration", False, directive + '<%! int n; %>', {}),
    ("allowed-declaration", True, directive + '<%! int n; %>', {"allowDeclarations": "True"}),
    ("scriptlet", False, '<% int n=1; %>' + directive, {}),
    ("included", False, directive + '<%@ include file="part.jspf" %>', {}),
    ("allowed-expression", True, directive + '<%= 1 %>', {"allowExpressions": "TRUE"}),
    ("xml-expression", False, root + '<jsp:expression>1</jsp:expression></jsp:root>', {}),
    ("xml-scriptlet", True, root + '<jsp:scriptlet>int n=1;</jsp:scriptlet></jsp:root>', {"allowScriptlets": "true"}),
    ("jar", False, directive + '<%= 1 %>', {}),
    ("tag-file", False, '<%@ taglib prefix="t" tagdir="/WEB-INF/tags" %><t:check/>',
     {"permittedTaglibs": "urn:extra"}),
    ("raw-body", True, directive + '<%@ taglib prefix="t" tagdir="/WEB-INF/tags" %>'
     '<t:check><%= 1 %><% int n = 2; %></t:check>', {}),
    ("raw-body-outside", False, directive + '<%@ taglib prefix="t" tagdir="/WEB-INF/tags" %>'
     '<t:check><jsp:body><%= 1 %></jsp:body></t:check><%= 2 %>', {}),
    ("prelude", False, "<%= 2 %>", {}),
    ("coda", False, "<%= 3 %>", {}),
    ("independent", True, directive + "plain", {}),
    ("allowed-request-time", True, directive + '<jsp:include page="<%= request.getServletPath() %>"/>',
     {"allowRTExpressions": "TrUe"}),
    ("request-time", False, directive + '<jsp:include page="<%= request.getServletPath() %>"/>', {}),
    ("xml-request-time", False, root + '<jsp:include page="%= request.getServletPath() %"/></jsp:root>', {}),
    ("permitted", True, directive + other, {"permittedTaglibs": "urn:extra  urn:other"}),
    ("forbidden", False, other + directive, {"permittedTaglibs": "urn:extra"}),
    ("path", True, directive + other.replace("urn:other", "/WEB-INF/other.tld"),
     {"permittedTaglibs": "urn:jsptld:/WEB-INF/other.tld"}),
    ("xml-markup", False, root.replace(' version=', ' xmlns:h="urn:html" version=') + '<h:p/></jsp:root>',
     {"permittedTaglibs": "urn:extra"}),
    ("xml-nested", True, root + '<x xmlns:t="urn:other">plain</x></jsp:root>',
     {"permittedTaglibs": "urn:extra"}),
    ("xml-alias", False, alias + '<j:expression>42</j:expression></jsp:root>', {}),
    ("xml-alias-allowed", True, alias + '<j:expression>42</j:expression></jsp:root>',
     {"allowExpressions": "true"}),
    ("xml-alias-scriptlet", False, alias + '<j:scriptlet>int n=1;</j:scriptlet></jsp:root>',
     {"allowExpressions": "true"}),
    ("xml-alias-declaration", False, alias + '<j:declaration>int n;</j:declaration></jsp:root>', {}),
    ("xml-forbidden", False, root.replace(' version=', ' xmlns:t="urn:other" version=') + '</jsp:root>', {"permittedTaglibs": "urn:extra"}),
]


def tld(uri, body=""):
    return ('<taglib xmlns="https://jakarta.ee/xml/ns/jakartaee" version="3.0">'
            f'<tlib-version>1.0</tlib-version><short-name>x</short-name><uri>{uri}</uri>{body}</taglib>')


def check(work, name, accepted, source, options):
    app = work / "app"
    web = app / "WEB-INF"
    web.mkdir(parents=True)
    page = "index.jspx" if name.startswith("xml-") else "index.jsp"
    (app / page).write_text(source)
    (app / "part.jspf").write_text('<%= 42 %>')
    validator = "PermittedTaglibsTLV" if "permittedTaglibs" in options else "ScriptFreeTLV"
    params = "".join(f'<init-param><param-name>{k}</param-name><param-value>{v}</param-value></init-param>'
                     for k, v in options.items())
    (web / "validator.tld").write_text(tld("urn:validator",
        f'<validator><validator-class>jakarta.servlet.jsp.jstl.tlv.{validator}</validator-class>{params}</validator>'))
    (web / "other.tld").write_text(tld("urn:other"))
    if name == "tag-file":
        (web / "tags").mkdir()
        (web / "tags/check.tag").write_text(directive + other + "tag")
    if name.startswith("raw-body"):
        (web / "tags").mkdir()
        (web / "tags/check.tag").write_text('<%@ tag body-content="tagdependent" %><jsp:doBody/>')
    if name in ("prelude", "coda"):
        (web / "policy.jspf").write_text(directive)
        (web / "web.xml").write_text(
            '<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">'
            '<jsp-config><jsp-property-group><url-pattern>*.jsp</url-pattern>'
            f'<include-{name}>/WEB-INF/policy.jspf</include-{name}>'
            '</jsp-property-group></jsp-config></web-app>')
    if name == "jar":
        (web / "lib").mkdir()
        with zipfile.ZipFile(web / "lib/policy.jar", "w") as jar:
            jar.write(web / "validator.tld", "META-INF/validator.tld")
        (web / "validator.tld").unlink()
    if name == "independent":
        (app / "other.jsp").write_text("<%= 1 %>")
    with zipfile.ZipFile(work / "app.war", "w") as war:
        for path in sorted(app.rglob("*")):
            if path.is_file():
                war.write(path, path.relative_to(app))
    commands = {
        "JspC": ["java", "-cp", os.pathsep.join(map(str, jars)), "org.apache.jasper.JspC",
                 "-uriroot", app, "-d", work / "out", "-die1", page,
                 *(["other.jsp"] if name == "independent" else [])],
        "unjw": [cli, "wasm", "--java-version", "25", work / "app.war", "-o", work / "app.wasm"],
    }
    for kind, cmd in commands.items():
        if (kind == "unjw" and "--reference-only" in sys.argv) or (kind == "JspC" and "--guest-only" in sys.argv):
            continue
        # Pages 4.0 identifies JSP elements by namespace URI. JspC with
        # JSTL 3.0.2 misses the disallowed scripting elements using "j:".
        differs = kind == "JspC" and name in {"xml-alias", "xml-alias-scriptlet", "xml-alias-declaration"}
        expect_success = accepted or differs
        proc = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if (proc.returncode == 0) != expect_success or (not expect_success and
                ("TagLibraryValidator" if kind == "JspC" else validator) not in proc.stdout):
            raise RuntimeError(f"{kind} {name} status {proc.returncode}\n{proc.stdout}")
        print("DIFF" if differs else "PASS", kind, name, flush=True)


with tempfile.TemporaryDirectory() as temp:
    for case in cases:
        check(Path(temp) / case[0], *case)
