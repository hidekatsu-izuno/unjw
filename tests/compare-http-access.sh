#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=target/debug/unjw
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work/classes" tests/fixtures/HttpAccessProbe.java
jar cfe "$work/app.jar" HttpAccessProbe -C "$work/classes" .
"$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
python3 - "$work" "$java" "$cli" <<'PY'
import http.server, subprocess, sys, threading, urllib.parse
work, java, cli = sys.argv[1:]
hits = []

class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *args):
        pass

    def do_POST(self):
        url = urllib.parse.urlsplit(self.path)
        port = url.port or self.server.server_port
        body = self.rfile.read(int(self.headers["Content-Length"]))
        hits.append((self.server.server_port, port, url.path, body))
        if url.path in ("/cross", "/same"):
            dest = other if url.path == "/cross" else origin
            self.send_response(307)
            self.send_header("Location", f"http://127.0.0.1:{dest}/done")
            data = b""
        else:
            self.send_response(200)
            data = (b"proxy/" if url.hostname else b"direct/") + body
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

servers = [http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler) for _ in range(3)]
origin, proxy, other = [server.server_port for server in servers]
for server in servers:
    threading.Thread(target=server.serve_forever, daemon=True).start()

def run(*args):
    hits.clear()
    out = subprocess.check_output([*args, str(origin), str(proxy)], timeout=180, text=True)
    return out.splitlines(), hits.copy()

ref = run(java, "-jar", work + "/app.jar")
assert ref[0] == ["307 200 direct/payload"] * 3 + ["307 200 proxy/payload"] * 3, ref
assert len(ref[1]) == 12 and sum(p == other for _, p, _, _ in ref[1]) == 2, ref
for restricted in (False, True):
    flags = ["--allow-outgoing", f"127.0.0.1:{origin}", "--allow-outgoing", f"127.0.0.1:{proxy}"] if restricted else ["--allow-outgoing", "127.0.0.0/8"]
    actual = run(cli, "run", "--allow-dir", "", "--allow-env", "", *flags, work + "/app.wasm", "--")
    expected = ref
    if restricted:
        lines = ref[0].copy()
        lines[1] = lines[4] = "denied"
        expected = (lines, [hit for hit in ref[1] if hit[1] != other])
    assert actual == expected, (expected, actual)
    print("PASS HttpAccessProbe", "port list" if restricted else "CIDR")
PY
