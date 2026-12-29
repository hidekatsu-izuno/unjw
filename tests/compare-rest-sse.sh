#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
javac --release 8 -cp "$api" -d "$work/classes" tests/fixtures/RestSseProbe.java
jar cfe "$work/app.jar" RestSseProbe -C "$work/classes" .
python3 -u - "$work/app.jar" "${1:-25}" <<'PYTHON'
import http.server, subprocess, sys, threading, time
seen=[]
peer_closed=threading.Event()
class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        assert self.headers.get("Accept")=="text/event-stream", self.headers
        seen.append(self.path)
        status={"/empty":204,"/missing":404,"/bad-retry":503}.get(self.path,200)
        if self.path=="/retry":
            status=503 if seen.count(self.path)==1 else 204
        self.send_response(status)
        if status==503:
            self.send_header("Retry-After","0" if self.path=="/retry" else "invalid")
        self.send_header("Content-Type","text/plain" if self.path=="/wrong" else "text/event-stream; charset=utf-8")
        self.end_headers()
        if self.path=="/events":
            body="\ufeff: hello\r\nevent: msg\rid: 42\nretry: 15\nretry: -1\ndata: 東京🚀\r\ndata:two\n\ndata:\n\ndata: partial".encode()
            for b in body:
                self.wfile.write(bytes([b]))
        elif self.path=="/split":
            self.wfile.write(b"data:"+b"x"*32768+b"\r\n\r\ndata:after\r\n\r\n")
        elif self.path=="/exact":
            self.wfile.write(b"data:"+b"x"*25+b"\r\n\r\ndata:after\r\n\r\n")
        elif self.path in ("/default-large","/large"):
            limit=32 if self.path=="/large" else 2*1024*1024
            self.wfile.write(b"data:"+b"x"*26+b"\n\ndata:"+b"x"*(limit-5)+b"\n\n")
        elif self.path=="/idle":
            self.wfile.write(b"data: ready\n\n")
            self.wfile.flush()
            self.connection.settimeout(6)
            if self.connection.recv(1)==b"":
                peer_closed.set()
        elif self.path=="/close":
            self.wfile.write(b"data: one\n\ndata: two\n\n")
with http.server.HTTPServer(("127.0.0.1",0),Handler) as server:
    threading.Thread(target=server.serve_forever,daemon=True).start()
    host="127.0.0.1:%d"%server.server_port
    subprocess.run(["target/debug/unjw","run","--java-version",sys.argv[2],"--allow-outgoing",host,
                    sys.argv[1],"--","http://"+host],check=True,timeout=240)
    server.shutdown()
    assert seen==["/events","/split","/exact","/empty","/wrong","/missing","/bad-retry","/retry","/retry","/default-large","/large","/close","/idle"],seen
    assert peer_closed.is_set(),"idle stream still connected"
PYTHON
