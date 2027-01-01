#!/usr/bin/env python3
"""Deferred map keys must be read again, even after the cursor is created."""
import tempfile
from pathlib import Path
from fixtures.jsp_war import check_http, compile_war, web

core = '<%@ taglib prefix="c" uri="jakarta.tags.core" %>'
pages = {
    "params.jsp": core + '<c:forEach items="#{paramValues[param.key]}" var="v">[${v}]</c:forEach>',
    "scope.jsp": core + "${requestScope.a=['A','B']; requestScope.b=['C','D']; key='a'; ''}"
                 '<c:forEach items="#{requestScope[key]}" var="v">'
                 "[${v}:${key='b'; v}:${v='X'; v}]</c:forEach>"
                 "|${requestScope.a[0]}${requestScope.a[1]}|${requestScope.b[0]}${requestScope.b[1]}",
    "nested.jsp": core + '<c:forEach items="#{paramValues.keys}" var="k">'
                  '<c:forEach items="#{paramValues[k]}" var="k">[${k}]</c:forEach>'
                  ':${k}</c:forEach>',
    "tokens.jsp": core + '<c:forTokens items="#{param[param.key]}" delims="," var="v">[${v}]</c:forTokens>',
}
expected = {
    "params.jsp?key=q&q=a&q=b": "[a][b]",
    "params.jsp?key=missing": "",
    "scope.jsp": "[A:C:X][D:D:X]|AB|XX",
    "nested.jsp?keys=q&keys=r&q=a&q=b&r=3": "[a][b]:q[3]:r",
    "tokens.jsp?key=q&q=a,b": "[a][b]",
}

for release in (8, 11, 17, 21, 25):
    with tempfile.TemporaryDirectory() as tmp:
        war, wasm = Path(tmp) / "app.war", Path(tmp) / "app.wasm"
        compile_war(war, wasm, pages, release, web, None)
        print(f"Java {release} deferred keys, {wasm.stat().st_size} bytes", flush=True)
        check_http(wasm, expected)
