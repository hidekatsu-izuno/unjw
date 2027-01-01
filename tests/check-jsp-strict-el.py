#!/usr/bin/env python3
"""JSP 4.0 section 3.3.4, including scoped and deferred names."""
from fixtures.jsp_war import check_war

web = ('<web-app version="6.1"><jsp-config><jsp-property-group>'
       '<url-pattern>/strict/*</url-pattern><error-on-el-not-found>true</error-on-el-not-found>'
       '</jsp-property-group></jsp-config></web-app>')
core = '<%@ taglib prefix="c" uri="jakarta.tags.core" %>'
tags = '<%@ taglib prefix="t" tagdir="/WEB-INF/tags" %>'
strict = '<%@ page errorOnELNotFound="true" %>'
loose = '<%@ page errorOnELNotFound="false" %>'


def probe(name):
    return '<c:catch var="failure">${' + name + '}ok</c:catch>${pageScope.failure}'


def missing(name):
    return 'jakarta.el.PropertyNotFoundException: Unknown identifier [' + name + ']'


pages = {
    "default.jsp": core + probe("absent"),
    "strict/config.jsp": core + probe("absent"),
    "strict/off.jsp": core + loose + probe("absent"),
    "on.jsp": core + strict + probe("absent.value"),
    "test.jsp": core + strict + '${false && absent}|${true ? "yes" : absent}|'
                '${empty param.missing}|${empty requestScope.missing}|'
                '<c:set var="found" value="ok" scope="application"/>${found}|'
                '${newName = 7}:${newName}',
    "strict/call.jsp": core + tags + '<t:optional/>|' + probe("after"),
    "call.jsp": core + tags + '<t:required/>|' + probe("after"),
    "WEB-INF/tags/optional.tag": core + probe("inner"),
    "WEB-INF/tags/required.tag": '<%@ tag errorOnELNotFound="true" %>' + core + probe("inner"),
    "loop.jsp": core + strict + '<c:forEach items="#{paramValues.q}" var="row">'
                '[${row}]</c:forEach>|' + probe("row"),
    "tokens.jsp": core + strict + '<c:forTokens items="#{param.q}" delims="," var="item">'
                  '[${item}]</c:forTokens>|' + probe("item"),
    "source.jsp": core + strict + '<c:catch var="problem">'
                  '<c:forEach items="#{absent}" var="row">bad</c:forEach>ok'
                  '</c:catch>${pageScope.problem}',
    "source-default.jsp": core + '<c:forEach items="#{absent}" var="row">bad</c:forEach>ok',
    "context.jsp": strict + '<%= pageContext.getELContext().getContext('
                   'jakarta.servlet.jsp.el.NotFoundELResolver.class) %>',
    "view.jspx": '<jsp:root xmlns:jsp="http://java.sun.com/JSP/Page" '
                 'xmlns:c="jakarta.tags.core" version="3.1">'
                 '<jsp:directive.page errorOnELNotFound="true"/>'
                 '<jsp:output omit-xml-declaration="yes"/>' + probe("unknown") + '</jsp:root>',
}
expected = {
    "default.jsp": "ok",
    "strict/config.jsp": missing("absent"),
    "strict/off.jsp": "ok",
    "on.jsp": missing("absent"),
    "test.jsp": "false|yes|true|true|ok|7:7",
    "strict/call.jsp": "ok|" + missing("after"),
    "call.jsp": missing("inner") + "|ok",
    "loop.jsp?q=a&q=b": "[a][b]|" + missing("row"),
    "tokens.jsp?q=a,b": "[a][b]|" + missing("item"),
    "source.jsp": missing("absent"),
    "source-default.jsp": "ok",
    "context.jsp": "true",
    "view.jspx": missing("unknown"),
}

check_war({"bad.jsp": strict + loose}, 17, reject="conflicting errorOnELNotFound")
check_war({"bad.jsp": '<%@ page errorOnELNotFound="typo" %>'}, 17, reject="invalid errorOnELNotFound")
for release in (8, 11, 17, 21, 25):
    check_war(pages, release, web, expected=expected)
    print(f"PASS JSP strict EL (Java {release}, {len(expected)} responses)", flush=True)
