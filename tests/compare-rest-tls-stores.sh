#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
javac --release 17 -cp "$api" -d "$work/classes" tests/fixtures/RestTlsStoresProbe.java
bash tests/rmi-test-keys.sh "$work"
openssl pkcs12 -in "$work/classes/server.p12" -passin pass:unjw-fixture -nodes -out "$work/server.pem"
openssl pkcs12 -in "$work/classes/client.p12" -passin pass:unjw-fixture -nokeys -out "$work/client.pem"
(cd "$work/classes" && jar cfe "$work/app.jar" RestTlsStoresProbe RestTlsStoresProbe.class trust.p12 client.p12)
python3 -u - "$work" <<'PYTHON'
import http.server, ssl, subprocess, sys, threading
root = sys.argv[1]
seen = []
class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        seen.append(self.connection.getpeercert()["subject"])
        self.send_response(200)
        self.send_header("Content-Length", "8")
        self.end_headers()
        self.wfile.write(b"verified")
with http.server.HTTPServer(("127.0.0.1", 0), Handler) as server:
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.load_cert_chain(root + "/server.pem")
    ctx.verify_mode = ssl.CERT_REQUIRED
    ctx.load_verify_locations(root + "/client.pem")
    server.socket = ctx.wrap_socket(server.socket, server_side=True)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    host = "127.0.0.1:%d" % server.server_port
    result = subprocess.check_output(["target/debug/unjw", "run", "--java-version", "25",
        "--allow-dir", "", "--allow-outgoing", host, root+"/app.jar", "--", "https://"+host],
        text=True, timeout=240)
    server.shutdown()
    thread.join()
    assert result.strip() == "ok", result
    assert len(seen) == 2 and all(cert == ((("commonName", "client"),),) for cert in seen), seen
    print("PASS REST client mutual TLS, store order and SSLContext reset")
PYTHON
