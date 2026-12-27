#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 11 -d "$work/classes" tests/fixtures/HttpRedirectLimitProbe.java
jar cfe "$work/app.jar" HttpRedirectLimitProbe -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    python3 - "$work" "$java" "$cli" "$version" <<'PY'
import difflib, http.server, subprocess, sys, threading
work, java, cli, version = sys.argv[1:]
observed = []
class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *args):
        pass
    def do_GET(self):
        observed.append(self.path)
        _, kind, step = self.path.split("/")
        step = int(step)
        body = f"body-{step}".encode()
        self.send_response(200 if step == 6 else 302)
        if step != 6:
            if kind == "chain" or step == 1:
                self.send_header("Location", f"/{kind}/{step+1}")
            elif kind == "bad":
                self.send_header("Location", "/bad path")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Connection", "close")
        self.end_headers()
        self.wfile.write(body)
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()
failed = False
for limit in (None, 0, 1, 2, 6):
    opts = [] if limit is None else [f"-Djdk.httpclient.redirects.retrylimit={limit}"]
    results = []
    for cmd in ([java, *opts, "-jar", work + "/app.jar"],
                [cli, "run", *opts, "--allow-outgoing", "127.0.0.1", work + "/app.wasm", "--"]):
        observed.clear()
        text = subprocess.check_output([*cmd, str(server.server_port)], text=True, timeout=60)
        results.append(text.splitlines(True) + [str(observed) + "\n"])
    count = 5 if limit is None else limit
    paths = [f"/{kind}/{step}" for kind in ("chain", "missing", "bad")
             for step in range(1, min(count, 6 if kind == "chain" else 2) + 1)]
    assert results[0][-1] == str(paths * 2) + "\n", results[0]
    if results[0] != results[1]:
        print("FAIL", version, limit)
        print("".join(difflib.unified_diff(*results)))
        failed = True
    else:
        print("PASS HttpRedirectLimitProbe", version, limit)
sys.exit(failed)
PY
done
