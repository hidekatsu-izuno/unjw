#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
javac --release 17 -cp "$api" -d "$work/classes" tests/fixtures/RestTransportProbe.java
jar cfe "$work/app.jar" RestTransportProbe -C "$work/classes" .
target/debug/unjw wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
openssl req -new -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=RestProbeRoot \
    -addext basicConstraints=critical,CA:TRUE -out "$work/ca.pem" -keyout "$work/ca.key" 2>"$work/openssl.log"
openssl req -new -newkey rsa:2048 -nodes -subj /CN=127.0.0.1 -keyout "$work/key.pem" \
    -out "$work/leaf.csr" 2>>"$work/openssl.log"
printf '%s\n' 'subjectAltName=IP:127.0.0.1' 'keyUsage=digitalSignature,keyEncipherment' >"$work/extensions"
openssl x509 -req -in "$work/leaf.csr" -CA "$work/ca.pem" -CAkey "$work/ca.key" \
    -set_serial 2 -days 1 -sha256 -extfile "$work/extensions" -out "$work/cert.pem"
python3 -u - "$work/app.wasm" "$work" <<'PYTHON'
import http.server, os, ssl, sys, subprocess, threading
seen = []
class Handler(http.server.BaseHTTPRequestHandler):
    def reply(self, status, payload):
        self.send_response(status)
        self.send_header("X-Status", "ok")
        self.send_header("Content-Type", "text/plain;charset=ISO-8859-1")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)
    def do_GET(self):
        seen.append((self.path, self.headers.get("X-Count"), self.headers.get("Accept")))
        if self.path == "/missing":
            self.reply(404, b"missing")
        else:
            self.reply(200, "café".encode("latin1"))
    def do_POST(self):
        seen.append((self.path, self.headers.get_content_type(), self.rfile.read(int(self.headers["Content-Length"]))))
        self.reply(200, b"sent")
def exercise(server, scheme):
    seen.clear()
    env = os.environ.copy()
    if scheme == "https":
        tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        tls.load_cert_chain(sys.argv[2] + "/cert.pem", sys.argv[2] + "/key.pem")
        server.socket = tls.wrap_socket(server.socket, server_side=True)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    host = "127.0.0.1:%d" % server.server_port
    def run(allow, *args):
        return subprocess.check_output(["target/debug/unjw", "run", "--allow-outgoing", allow,
            sys.argv[1], "--", scheme + "://" + host, *args], env=env, text=True, timeout=180).strip()
    assert run("", "deny") == "denied"
    assert not seen, seen
    print("PASS outgoing denied")
    if scheme == "https":
        assert run(host, "untrusted") == "denied"
        assert not seen, seen
        print("PASS untrusted server rejected")
        env["SSL_CERT_FILE"] = sys.argv[2] + "/ca.pem"
    assert run(host) == "ok"
    server.shutdown()
    thread.join()
    assert len(seen) == 12, seen
    assert seen[:2] == [("/books/5?a=b", "3", "text/plain")] * 2, seen
    assert seen[2] == ("/echo", "text/plain", "café".encode()), seen
    assert seen[3][0] == "/missing", seen
    assert seen[4:8] == [seen[0]] * 4, seen
    assert seen[8:11] == [seen[2],seen[0],seen[3]], seen
    assert seen[11][:2] == ("/","9"), seen
    print("PASS REST", scheme, "requests, responses, futures, callbacks, reactive providers and client lifetime")

for scheme in ("http", "https"):
    with http.server.HTTPServer(("127.0.0.1", 0), Handler) as server:
        exercise(server, scheme)
PYTHON
