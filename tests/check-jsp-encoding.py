#!/usr/bin/env python3
"""Check per-file JSP decoding and the actual bytes sent by a compiled WAR."""
import codecs
from fixtures.jsp_war import check_war

root = ('<jsp:root xmlns:jsp="http://java.sun.com/JSP/Page" version="3.1">'
        '<jsp:output omit-xml-declaration="yes"/><p>café3</p></jsp:root>')
files = {
    "index.jsp": codecs.BOM_UTF8 + (
        '<%@ taglib prefix="f" tagdir="/WEB-INF/tags" %>'
        '<%@ include file="WEB-INF/one.jspf" %>'
        '<%@ include file="WEB-INF/two.jspf" %>'
        '<%@ page pageEncoding="UTF8" %><f:read/>終').encode(),
    "WEB-INF/one.jspf": codecs.BOM_UTF16_LE + (
        '<%@ page pageEncoding="UTF-16" %>東京3').encode("utf-16-le"),
    "WEB-INF/two.jspf": codecs.BOM_UTF32_BE + '😀'.encode("utf-32-be"),
    "WEB-INF/tags/read.tag": codecs.BOM_UTF16_BE + (
        '<%@ tag pageEncoding="UTF-16BE" %>大阪').encode("utf-16-be"),
    "order.jsp": ('<%@ page contentType="text/plain;charset=UTF-8" %>'
                  '<%-- <%@ page pageEncoding="US-ASCII" %> --%>'
                  '<%@ page pageEncoding="windows-31j" %>東京').encode("cp932"),
    "wide.jsp": codecs.BOM_UTF32_LE + (
        '<%@ page contentType="text/plain;charset=UTF-8" %>海😀').encode("utf-32-le"),
    "xml.jspx": ('<?xml version="1.0" encoding="ISO-8859-1"?>' + root).encode("latin1"),
    "root.jsp": ("<!--leading comment-->" + root).encode(),
    "configured.jsp": ('<%@ page contentType="text/plain;charset=UTF-8" %>'
                       '<%@ page pageEncoding="UTF-16BE" %>甲').encode("utf-16-be"),
    "classic.jspx": b"ordinary ${1+2}",
    "xml16.jspx": codecs.BOM_UTF16_LE + (
        '<?xml version="1.0" encoding="UTF-16"?>' + root).encode("utf-16-le"),
}
expected = {"index.jsp": "東京3😀大阪終", "order.jsp": "東京", "wide.jsp": "海😀",
            "xml.jspx": "<p>café3</p>", "root.jsp": "<p>café3</p>",
            "configured.jsp": "甲", "classic.jspx": "ordinary 3", "xml16.jspx": "<p>café3</p>"}


bad = "conflicting JSP encodings"
check_war({"index.jsp": codecs.BOM_UTF8 + b'<%@ page pageEncoding="ASCII" %>'},
            17, reject=bad)
check_war({"index.jsp": b'<%@ page pageEncoding="UTF-8" %>'}, 17,
            '<web-app version="6.1"><jsp-config><jsp-property-group>'
            '<url-pattern>*.jsp</url-pattern><page-encoding>ISO-8859-1</page-encoding>'
            '</jsp-property-group></jsp-config></web-app>', bad)
check_war({"index.jspx": codecs.BOM_UTF8 + files["xml.jspx"].decode("latin1").encode()}, 17, reject=bad)
check_war({"index.jsp": codecs.BOM_UTF16_BE + b"\xd8\x00"}, 17, reject="invalid UTF-16BE")
check_war({"index.jsp": codecs.BOM_UTF32_LE + b"\x00\x00\x11\x00"}, 17, reject="invalid UTF-32LE")
check_war({"index.jsp": b'<%@ include file="WEB-INF/bad.jspf" %>',
             "WEB-INF/bad.jspf": codecs.BOM_UTF16_LE +
             '<%@ page pageEncoding="UTF-16BE" %>'.encode("utf-16-le")},
            17, reject="/WEB-INF/bad.jspf:1")
for release in (8, 11, 17, 21, 25):
    check_war(files, release,
                '<web-app version="6.1"><jsp-config><jsp-property-group>'
                '<url-pattern>/configured.jsp</url-pattern><page-encoding>UTF-16BE</page-encoding>'
                '</jsp-property-group><jsp-property-group><url-pattern>/classic.jspx</url-pattern>'
                '<is-xml>false</is-xml></jsp-property-group></jsp-config></web-app>', expected=expected)
    print(f"PASS JSP encodings (Java {release}, {len(expected)} responses)", flush=True)
