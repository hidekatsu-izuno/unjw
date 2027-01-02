#!/usr/bin/env bash
# Parse minimal deployment descriptors without starting a Servlet container.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
check() {
    local expected=$1
    python3 - "$work/app.war" "$2" <<'PY'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "w") as war:
    war.writestr("WEB-INF/web.xml", sys.argv[2])
    war.writestr("index.html", "ok")
PY
    if "$cli" wasm "$work/app.war" -o "$work/app.wasm" >"$work/log" 2>&1; then
        [[ $expected == ok ]] || { echo "unexpected success for $2"; exit 1; }
    else
        [[ $expected != ok ]] && grep -Fq "$expected" "$work/log" || { cat "$work/log"; exit 1; }
    fi
}
check ok '<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1"><display-name>A &amp; B</display-name></web-app>'
check ok '<!DOCTYPE web-app PUBLIC "-//Sun Microsystems, Inc.//DTD Web Application 2.3//EN" "http://java.sun.com/dtd/web-app_2_3.dtd"><web-app/>'
check ok '<web-app><!-- <!DOCTYPE example> --><display-name><![CDATA[A & B]]></display-name></web-app>'
check 'DTD is not allowed' '<?xml version="1.0"?><!-- comment --><?tag data?><!DOCTYPE web-app [<!ENTITY foo "x">]><web-app/>'
check 'expected a web-app element' '<web-fragment/>'
echo "PASS deployment XML"
