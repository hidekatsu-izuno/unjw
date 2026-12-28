#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
javac --release 17 -cp "$api" -d "$work/classes" tests/fixtures/RestSseReconnectProbe.java
jar cfe "$work/app.jar" RestSseReconnectProbe -C "$work/classes" .
python3 -u - "$work/app.jar" <<'PYTHON'
import http.server, select, subprocess, sys, threading
ack=threading.Event()
seen=[]
streamed=[]
class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        seen.append(self.headers.get("Last-Event-ID"))
        body=b"id: 42\nretry: 1\ndata: first\n\n" if len(seen)==1 else b"data: second\n\n"
        self.send_response(200)
        self.send_header("Content-Type","text/event-stream")
        # Force a truncated response after the first complete event.
        self.send_header("Content-Length",str(len(body)+(len(seen)==1)))
        self.end_headers()
        self.wfile.write(body)
        self.wfile.flush()
        if len(seen)==1:
            streamed.append(ack.wait(5))
with http.server.HTTPServer(("127.0.0.1",0),Handler) as server:
    threading.Thread(target=server.serve_forever,daemon=True).start()
    host="127.0.0.1:%d"%server.server_port
    p=subprocess.Popen(["target/debug/unjw","run","--java-version","25","--allow-outgoing",host,
                    sys.argv[1],"--","http://"+host],stdout=subprocess.PIPE,text=True)
    try:
        assert select.select([p.stdout],[],[],240)[0], "event timed out"
        assert p.stdout.readline().strip()=="received first"
        ack.set()
        out,_=p.communicate(timeout=30)
        assert p.returncode==0 and out.strip()=="received second",(p.returncode,out)
        assert seen==[None,"42"],seen
        assert streamed==[True],"callback delayed until end of response"
        print("PASS SSE reconnect and Last-Event-ID")
    finally:
        ack.set()
        if p.poll() is None:
            p.kill()
            p.wait()
        server.shutdown()
PYTHON
