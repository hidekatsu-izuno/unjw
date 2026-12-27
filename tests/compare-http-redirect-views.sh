#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=target/debug/unjw
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work/classes" tests/fixtures/HttpRedirectViewsProbe.java
jar cfe "$work/app.jar" HttpRedirectViewsProbe -C "$work/classes" .
"$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
python3 - "$work" "$java" "$cli" <<'PY'
import http.server, subprocess, sys, threading
work, java, cli = sys.argv[1:]
observed = []
class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *args):
        pass
    def do_GET(self):
        names = ("Authorization", "Cookie", "Origin", "Referer", "Proxy-Authorization")
        observed.append((self.path, tuple(self.headers.get(key) for key in names)))
        body = self.rfile.read(int(self.headers.get('Content-Length', 0)))
        if self.path.startswith('/start/'):
            self.send_response(int(self.path.split('/')[-1]))
            # 301 stays on the first origin. All other chains change ports.
            target = '/middle' if self.path == '/start/301' else f'http://127.0.0.1:{other.server_port}/middle'
            self.send_header('Location', target)
            data = b''
        elif self.path == '/middle':
            self.send_response(307)
            self.send_header('Location', '/finish')
            data = b''
        else:
            self.send_response(200)
            data = self.command.encode() + b'/' + body
        self.send_header('Content-Length', str(len(data)))
        self.end_headers()
        self.wfile.write(data)
    do_POST = do_GET
first, other = [http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler) for _ in range(2)]
for server in first, other:
    threading.Thread(target=server.serve_forever, daemon=True).start()
for name, command in [('ref', [java, '-jar', work + '/app.jar']),
                      ('out', [cli, 'run', '--allow-dir', '', '--allow-env', '', '--allow-outgoing', '127.0.0.1', work + '/app.wasm', '--'])]:
    observed.clear()
    with open(work + '/' + name, 'wb') as out:
        subprocess.run(command + [str(first.server_port)], check=True, stdout=out, timeout=120)
    original = ("example", "id=test", "local", "local", None)
    expected = []
    for status in (301, 302, 303, 307, 308):
        forwarded = original if status == 301 else (None,) * len(original)
        expected.extend([(f"/start/{status}", original), ("/middle", forwarded), ("/finish", forwarded)])
    assert observed == expected, (name, observed)
PY
diff -u "$work/ref" "$work/out"
echo "PASS HttpRedirectViewsProbe (Java $version)"
