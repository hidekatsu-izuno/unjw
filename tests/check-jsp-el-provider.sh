#!/usr/bin/env bash
# Compile identical pages with and without a registered ExpressionFactory.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_EL_STANDALONE:-$repo/jakarta/el/jakarta.el-api/6.0.1/jakarta.el-api-6.0.1.jar}
work=$(mktemp -d)
pid=
cleanup() {
    if [[ -n $pid ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" || true; fi
    rm -rf "$work"
}
trap cleanup EXIT
classes="$work/app/WEB-INF/classes"
mkdir -p "$classes/META-INF/services"
javac --release 17 -cp "$api" -d "$classes" tests/fixtures/JspElFactory.java
echo '<web-app version="6.1"/>' > "$work/app/WEB-INF/web.xml"
cat > "$work/app/index.jsp" <<'JSP'
<%@ taglib prefix="c" uri="jakarta.tags.core" %>${1 + 2}|<c:out value="${param.q}"/>|<c:forEach items="#{paramValues.q}">x</c:forEach>|\${literal}
JSP
cat > "$work/app/view.jspx" <<'JSP'
<jsp:root xmlns:jsp="http://java.sun.com/JSP/Page" version="3.1"><jsp:output omit-xml-declaration="yes"/><p title="${param.q}">${2 + 3}</p></jsp:root>
JSP
mkdir -p "$work/app/WEB-INF/tags"
printf '%s' '${param.q}' > "$work/app/WEB-INF/tags/read.tag"
printf '%s' '<%@ taglib prefix="f" tagdir="/WEB-INF/tags" %><f:read/>' > "$work/app/tag.jsp"
check() {
    local variant=$1
    jar cf "$work/app.war" -C "$work/app" .
    "$cli" wasm --java-version 17 "$work/app.war" -o "$work/$1.wasm"
    "$cli" run --listen 127.0.0.1:0 "$work/$1.wasm" >"$work/log" 2>&1 &
    pid=$!
    local url= expected body
    for ((i=0; i<1800; i++)); do
        url=$(sed -n 's|.*Serving HTTP on \(http://127\.0\.0\.1:[0-9]*/\).*|\1|p' "$work/log")
        if [[ -n $url ]]; then break; fi
        kill -0 "$pid" 2>/dev/null || break
        sleep 0.1
    done
    local path
    for path in index.jsp index.jsp view.jspx tag.jsp; do
        expected=$2
        shift
        if [[ -z $url ]] || ! body=$(curl --noproxy '*' -sS --max-time 45 "${url}${path}?q=hello") || [[ $body != "$expected" ]]; then
            cat "$work/log" >&2
            echo "Expected $expected, got ${body:-no response}" >&2
            exit 1
        fi
    done
    kill "$pid"
    wait "$pid" || true
    pid=
    echo "PASS $variant $(wc -c <"$work/$variant.wasm") bytes"
}
ordinary=('3|hello|x|${literal}' '3|hello|x|${literal}' '<p title="hello">5</p>' hello)
check builtin "${ordinary[@]}"
printf '  # reserved\r\n\t \r\n' > "$classes/META-INF/services/jakarta.el.ExpressionFactory"
check comments "${ordinary[@]}"
# Allow room for the resource and its index, never an entire EL implementation.
if (( $(wc -c <"$work/comments.wasm") > $(wc -c <"$work/builtin.wasm") + 65536 )); then
    echo "Comment-only service pulled in the EL evaluator" >&2
    exit 1
fi
echo JspElFactory > "$classes/META-INF/services/jakarta.el.ExpressionFactory"
custom=('1:${1 + 2}|2:${param.q}|xx|${literal}' '4:${1 + 2}|5:${param.q}|xx|${literal}'
    '<p title="7:${param.q}">8:${2 + 3}</p>' '9:${param.q}')
check registered "${custom[@]}"
mkdir -p "$work/app/WEB-INF/lib"
jar cf "$work/app/WEB-INF/lib/provider.jar" -C "$classes" .
mv "$classes" "$work/original-classes"
mkdir -p "$classes/META-INF/services"
printf '# first descriptor is empty\r\n' > "$classes/META-INF/services/jakarta.el.ExpressionFactory"
check library "${custom[@]}"
# These providers never delegate to the builtin evaluator. Leave headroom
# for ordinary service lookup, while detecting a return of full reflection.
for variant in registered library; do
    if (( $(wc -c <"$work/$variant.wasm") > $(wc -c <"$work/builtin.wasm") + 262144 )); then
        echo "$variant linked the unused EL evaluator" >&2
        exit 1
    fi
done
# A setter can hide the WAR service before the first application lookup.
# After restoring the context loader, subsequent pages reuse the same factory.
cat > "$work/app/index.jsp" <<'JSP'
<% ClassLoader saved = Thread.currentThread().getContextClassLoader();
   Thread.currentThread().setContextClassLoader(ClassLoader.getPlatformClassLoader()); %>${1 + 2}<%
   Thread.currentThread().setContextClassLoader(saved); %>
JSP
check hidden 3 3 '<p title="hello">5</p>' hello
