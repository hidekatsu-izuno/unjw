#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
classpath=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}/org/apache/tomcat/embed/tomcat-embed-websocket/11.0.27/tomcat-embed-websocket-11.0.27.jar
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
web="$work/app/WEB-INF"
mkdir -p "$web/classes" "$web/lib"
cat >"$work/Endpoints.java" <<'JAVA'
import jakarta.websocket.*;
import jakarta.websocket.server.*;
import java.util.Set;

public class Endpoints {
    @ServerEndpoint("/chat/{room}")
    public static class Chat {
        @OnOpen public void open(Session session, @PathParam("room") Integer room) {}
        @OnMessage public String reply(@PathParam("room") String room, String text) {
            return room + text;
        }
    }
    @ServerEndpoint("/bad")
    public static class Duplicate {
        @OnOpen public void first() {}
        @OnOpen public void second(Session session) {}
    }
    @ServerEndpoint("/bad")
    public static class NoConstructor {
        public NoConstructor(int id) {}
    }
    @ServerEndpoint("/bad/{room}")
    public static class BadParameter {
        @OnOpen public void open(@PathParam("room") Object room) {}
    }
    @ServerEndpoint("/chat/main")
    public static class Main { @OnOpen public void open(Session session) {} }
    @ServerEndpoint("/chat/{other}")
    public static class Other { @OnOpen public void open(Session session) {} }
    @ServerEndpoint("/chat/{id}/{id}")
    public static class Invalid { @OnOpen public void open(Session session) {} }
    public abstract static class Base implements ServerApplicationConfig {}
    public static class SelectNone extends Base {
        public Set<Class<?>> getAnnotatedEndpointClasses(Set<Class<?>> classes) {
            return Set.of();
        }
        public Set<ServerEndpointConfig> getEndpointConfigs(Set<Class<? extends Endpoint>> types) {
            return Set.of();
        }
    }
}
JAVA
javac --release 17 -cp "$classpath" -d "$work/classes" "$work/Endpoints.java"
cp "$work/classes/"{Endpoints,Endpoints\$Chat,Endpoints\$Base}.class "$web/classes/"
library() {
    jar cf "$web/lib/chats.jar" -C "$work/classes" "Endpoints\$$1.class"
}
compile() {
    jar cf "$work/app.war" -C "$work/app" .
    target/debug/unjw compile --java-version 25 "$work/app.war" -o "$work/app.wasm"
}
check() {
    compile
    python3 - "$work/app.wasm" "$@" <<'PY'
import json, sys
with open(sys.argv[1], 'rb') as f:
    def uleb():
        n = 0
        for shift in range(0, 35, 7):
            b = f.read(1)[0]
            n |= (b & 127) << shift
            if b < 128:
                return n
        raise ValueError("invalid section length")
    f.seek(8)
    while kind := f.read(1):
        size = uleb()
        end = f.tell() + size
        if kind == b'\0' and f.read(uleb()) == b'unjw-archive-servlet':
            data = json.loads(f.read(end - f.tell()))
            break
        f.seek(end)
    else:
        raise AssertionError("missing servlet section")
routes = data.get('websockets', []) if isinstance(data, dict) else []
expected = {'Chat': '/chat/{room}', 'Main': '/chat/main'}
assert sorted(routes, key=lambda r: r['class']) == [
    {'class': 'Endpoints$' + k, 'path': expected[k]} for k in sys.argv[2:]
], routes
PY
}
library Main
check Chat Main
library Other
if compile >"$work/error" 2>&1; then exit 1; fi
grep -F 'equivalent WebSocket endpoint path' "$work/error"
grep -F 'chats.jar!/Endpoints$Other.class' "$work/error"
cp "$work/classes/Endpoints\$SelectNone.class" "$web/classes/"
check
rm "$web/classes/Endpoints\$SelectNone.class"
library Duplicate
if compile >"$work/error" 2>&1; then exit 1; fi
grep -F 'Duplicate or inaccessible WebSocket callback' "$work/error"
library NoConstructor
if compile >"$work/error" 2>&1; then exit 1; fi
grep -F 'needs a public no-argument constructor' "$work/error"
library BadParameter
if compile >"$work/error" 2>&1; then exit 1; fi
grep -F 'Unsupported WebSocket callback signature' "$work/error"
library Invalid
if compile >"$work/error" 2>&1; then exit 1; fi
grep -F 'invalid or repeated path parameter id' "$work/error"
echo '<web-app metadata-complete="true"><absolute-ordering/></web-app>' >"$web/web.xml"
check Chat
echo 'PASS WebSocket WAR discovery'
