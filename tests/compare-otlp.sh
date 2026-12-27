#!/usr/bin/env bash
# Exercise OTLP over a local TLS connection. No external collector or Java SDK exporter.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
cat > "$work/Command.java" <<'JAVA'
public class Command {
    public static void main(String[] args) {
        System.out.println("command");
        if (args.length > 1) System.exit(7);
    }
}
JAVA
javac --release 17 -d "$work/classes" "$work/Command.java"
jar cfe "$work/app.jar" Command -C "$work/classes" .
javac --release 17 -cp "$tomcat" -d "$work/war/WEB-INF/classes" tests/fixtures/LocalWorkServlet.java
jar cf "$work/web.war" -C "$work/war" .
"$cli" wasm "$work/app.jar" -o "$work/off.wasm"
"$cli" wasm --enable-opentelemetry "$work/app.jar" -o "$work/on.wasm"
"$cli" wasm --enable-opentelemetry "$work/web.war" -o "$work/web.wasm"
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=localhost \
    -addext subjectAltName=IP:127.0.0.1 -out "$work/ca.pem" -keyout "$work/key.pem" 2>/dev/null
SSL_CERT_FILE="$work/ca.pem" python3 - "$cli" "$work" <<'PY'
import http.client, http.server, json, pathlib, queue, re, ssl, subprocess, sys, threading, time
cli, root = sys.argv[1], pathlib.Path(sys.argv[2])
received = queue.Queue()
class Collector(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args): pass
    def do_POST(self):
        raw = self.rfile.read(int(self.headers["Content-Length"]))
        received.put((self.path, self.headers.get_content_type(), raw))
        body = b"{}"
        if self.path.startswith("/redirect/"):
            self.send_response(307)
            self.send_header("Location", base + "v1/traces")
        else:
            self.send_response(200)
            if self.path.startswith("/partial/"):
                body = b'{"partialSuccess":{"rejectedSpans":"1","errorMessage":"PRIVATE"}}'
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Collector)
ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
ctx.load_cert_chain(root/"ca.pem", root/"key.pem")
server.socket = ctx.wrap_socket(server.socket, server_side=True)
threading.Thread(target=server.serve_forever, daemon=True).start()
authority = "127.0.0.1:" + str(server.server_port)
base = "https://" + authority + "/collector/"
endpoint = ["--otlp-endpoint", base]
config = root / "test.json"
config.write_text(json.dumps({"run": endpoint}))
on = root / "on.wasm"
def run(*args, code=0):
    result = subprocess.run([cli, "run", *args], capture_output=True, timeout=120)
    assert result.returncode == code, (args, result.returncode, result.stdout, result.stderr)
    if code in [0, 7]:
        assert result.stdout == b"command\n", result
    return result.stderr

def batch():
    path, mime, raw = received.get(timeout=6)
    assert path == "/collector/v1/traces" and mime == "application/json", (path, mime)
    assert b"PRIVATE" not in raw and b"/local" not in raw
    scope, = json.loads(raw)["resourceSpans"][0]["scopeSpans"]
    assert scope["scope"]["name"] == "unjw.runtime"
    for span in scope["spans"]:
        for field, width in [("traceId", 32), ("spanId", 16)]:
            value = span[field]
            assert re.fullmatch("[0-9a-f]+", value) and len(value) == width and int(value, 16)
        assert 0 < int(span["startTimeUnixNano"]) <= int(span["endTimeUnixNano"])
    return scope["spans"]

run(on)
assert b"--enable-opentelemetry" in run(*endpoint, root/"off.wasm", code=1)
assert b"--allow-outgoing" in run("--allow-outgoing", "", *endpoint, on, code=1)
for invalid in ["https://PRIVATE@" + authority, base + "?PRIVATE", base + "#PRIVATE", "file:///tmp/PRIVATE"]:
    err = run("--otlp-endpoint", invalid, on, code=1)
    assert b"--otlp-endpoint" in err and b"PRIVATE" not in err
assert received.empty()
for options, args, exit_code in [(["--config", config], ["PRIVATE"], 0),
                                 (endpoint, ["PRIVATE", "fail"], 7)]:
    err = run(*options, "--allow-outgoing", authority, on, "--", *args, code=exit_code)
    assert b"export failed" not in err, err
    span, = batch()
    assert (span["name"], span["kind"], span["status"]["code"]) == ("unjw.run", 1, 2 if exit_code else 0)
for path in ("redirect", "partial"):
    err = run("--otlp-endpoint", "https://" + authority + "/" + path, on)
    assert b"export failed" in err and b"PRIVATE" not in err, err
    assert received.get(timeout=6)[0] == "/" + path + "/v1/traces"
    assert received.empty(), "replayed a rejected export"
print("PASS OTLP activation, command, config, exit status, redirects and partial rejection", flush=True)
log = root/"log"
with log.open("w") as output:
    app = subprocess.Popen([cli, "run", *endpoint, "--listen", "127.0.0.1:0", root/"web.wasm"],
                           stdout=output, stderr=output)
    try:
        deadline = time.monotonic() + 120
        while app.poll() is None and time.monotonic() < deadline:
            match = re.search(r"Serving HTTP on http://127.0.0.1:(\d+)", log.read_text())
            if match: break
            time.sleep(.1)
        else: raise RuntimeError(log.read_text())
        for _ in range(2):
            conn = http.client.HTTPConnection("127.0.0.1", int(match[1]), timeout=30)
            conn.request("GET", "/local?id=1&secret=PRIVATE", headers={"X-Request":"PRIVATE"})
            response = conn.getresponse()
            assert response.status == 200 and b"PRIVATE" in response.read()
            conn.close()
    finally:
        app.terminate()
        app.wait(timeout=30)
assert app.returncode == 0, log.read_text()
spans = batch()
if len(spans) == 1: spans.extend(batch())
assert len(spans) == 2 and spans[0]["traceId"] != spans[1]["traceId"]
for s in spans:
    assert (s["name"], s["kind"], s["status"]["code"]) == ("GET", 2, 0)
    attrs = {a["key"]: a["value"] for a in s["attributes"]}
    assert attrs == {"http.request.method":{"stringValue":"GET"}, "http.response.status_code":{"intValue":"200"}}
assert received.empty()
server.shutdown()
server.server_close()
assert b"export failed" in run(*endpoint, on)
print("PASS OTLP Servlet, shutdown, privacy and collector failure")
PY
