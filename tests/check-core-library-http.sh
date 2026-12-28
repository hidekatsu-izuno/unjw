#!/usr/bin/env bash
# Run under tools/low-load. All connections stay on the local test server.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 21 -d "$work" tests/fixtures/CoreLibraryHttpProbe.java
jar cfe "$work/app.jar" CoreLibraryHttpProbe -C "$work" CoreLibraryHttpProbe.class
python3 - "${UNJW_CLI:-target/debug/unjw}" "$work/app.jar" <<'PY'
import http.server, subprocess, sys, threading
seen = []

class Handler(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        self.rfile.read(int(self.headers["Content-Length"]))
        self.reply(401)

    def do_CONNECT(self):
        self.reply(407)

    do_GET = do_CONNECT

    def reply(self, code):
        seen.append(self.command)
        self.send_response(code)
        self.send_header("Content-Length", "3")
        self.end_headers()
        self.wfile.write(b"err")

with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    port = str(server.server_port)
    subprocess.run([sys.argv[1], "run", "--java-version", "25", "--allow-outgoing",
                    "127.0.0.1:" + port, sys.argv[2], "--", port], check=True, timeout=300)
    assert seen == ["POST", "POST", "GET", "CONNECT"], seen
PY
