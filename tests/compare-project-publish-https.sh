#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p src/main/java
echo 'public class Library {}' >src/main/java/Library.java
echo '{"project":{"name":"lib","groupId":"org.demo","version":"1"}}' >unjw.config.json
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj '/CN=localhost' \
    -addext 'subjectAltName=IP:127.0.0.1' -keyout key.pem -out cert.pem 2>/dev/null
SSL_CERT_FILE="$work/cert.pem" UNJW_PUBLISH_TOKEN=test-token python3 - "$cli" <<'PY'
from http.server import BaseHTTPRequestHandler, HTTPServer
from threading import Thread
import ssl, subprocess, sys

files = {}
class Handler(BaseHTTPRequestHandler):
    def do_PUT(self):
        assert self.headers.get('Authorization') == 'Bearer test-token'
        assert self.headers.get('If-None-Match') == '*'
        body = self.rfile.read(int(self.headers['Content-Length']))
        if self.path in files:
            self.send_error(412)
            return
        files[self.path] = body
        self.send_response(201)
        self.end_headers()

server = HTTPServer(('127.0.0.1', 0), Handler)
ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
ctx.load_cert_chain('cert.pem', 'key.pem')
server.socket = ctx.wrap_socket(server.socket, server_side=True)
Thread(target=server.serve_forever, daemon=True).start()
cmd = [sys.argv[1], 'publish', '--repository', f'https://127.0.0.1:{server.server_port}/repo']
subprocess.run(cmd, check=True, timeout=60)
prefix = '/repo/org/demo/lib/1/lib-1'
assert list(files) == [prefix+'.jar', prefix+'.pom']
assert files[prefix+'.jar'].startswith(b'PK')
assert b'<artifactId>lib</artifactId>' in files[prefix+'.pom']
failure = subprocess.run(cmd, capture_output=True, timeout=60)
assert failure.returncode and b'412' in failure.stderr and b'test-token' not in failure.stderr
server.shutdown()
PY
echo 'PASS Maven HTTPS upload, authentication and rejection'
