#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
annotations="$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"
javac --release 17 -cp "$api:$annotations" -d "$work/classes" tests/fixtures/RestWriterProbe.java
jar cfe "$work/app.jar" RestWriterProbe -C "$work/classes" .
python3 -u - "$work/app.jar" <<'PYTHON'
import http.server, sys, subprocess, threading
seen = []
class Handler(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        seen.append((self.headers.get("Content-Type"), self.headers.get("X-Writer"), self.rfile.read(int(self.headers["Content-Length"]))))
        self.send_response(200)
        self.send_header("Content-Type", "application/reply")
        self.send_header("Content-Length", "8")
        self.end_headers()
        self.wfile.write(b"filtered")
with http.server.HTTPServer(("127.0.0.1",0), Handler) as server:
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    host = "127.0.0.1:%d" % server.server_port
    result = subprocess.check_output(["target/debug/unjw","run","--java-version","25","--allow-outgoing",host,
                                      sys.argv[1],"--","http://"+host], text=True, timeout=240)
    server.shutdown()
    thread.join()
    assert result.strip() == "ok", result
    assert seen == [("application/probe","custom",b"hello")] * 2 + [
        ("application/probe",None,b"[plain"),
        ("application/probe","custom",b"[<(wrapped)>"),
        ("application/probe",None,b"[<(changed)>"),
        ("application/probe",None,b"[<(changed)>")] + [
        ("application/probe",None,b"!C")] * 2, seen
    print("PASS REST request streams, interceptors, buffered reader and writer type, media, priority, header isolation and failure before send")
PYTHON
