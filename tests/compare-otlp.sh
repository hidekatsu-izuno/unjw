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
if [[ ${1:-} == --logs ]]; then
    cp=${UNJW_OTEL_CLASSPATH:?Set UNJW_OTEL_CLASSPATH to the reference jars}
    javac --release 17 -cp "$tomcat:$cp" -d "$work/war/WEB-INF/classes" tests/fixtures/otel/TelemetryLogServlet.java
else
    javac --release 17 -cp "$tomcat" -d "$work/war/WEB-INF/classes" tests/fixtures/LocalWorkServlet.java
fi
jar cf "$work/web.war" -C "$work/war" .
"$cli" wasm "$work/app.jar" -o "$work/off.wasm"
"$cli" wasm --enable-opentelemetry "$work/app.jar" -o "$work/on.wasm"
"$cli" wasm --enable-opentelemetry "$work/web.war" -o "$work/web.wasm"
if [[ ${1:-} == --logs ]]; then
    javac --release 17 -cp "$cp" -d "$work/logs" tests/fixtures/otel/TelemetryLogsProbe.java
    jar cfe "$work/logs.jar" TelemetryLogsProbe -C "$work/logs" .
    "$cli" wasm --enable-opentelemetry "$work/logs.jar" -o "$work/logs.wasm"
fi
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
config.write_text(json.dumps({"run": {"args": endpoint}}))
on = root / "on.wasm"
def run(*args, code=0):
    result = subprocess.run([cli, "run", *args], capture_output=True, timeout=120)
    assert result.returncode == code, (args, result.returncode, result.stdout, result.stderr)
    if code in [0, 7]:
        assert result.stdout == b"command\n", result
    return result.stderr

def batch(entry=None):
    path, mime, raw = entry or received.get(timeout=6)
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

if (root/"logs.wasm").exists():
    def logs(*args):
        p = subprocess.run([cli, "run", *args, root/"logs.wasm"], capture_output=True, timeout=120)
        assert p.returncode == 0 and b'export failed' not in p.stderr and b'timed out' not in p.stderr, (p.stderr, p.stdout)
        assert b"skipping invalid" not in p.stderr, p.stderr
        assert b"PRIVATE" not in p.stderr
        return p.stdout.decode().splitlines()
    disabled = logs()
    assert disabled[0] == "true" and "caught cycle" not in disabled
    assert received.empty()
    output = logs(*endpoint, "--allow-outgoing", authority)
    assert output[0] == "false" and output[-1] == "emitted", output
    assert output[-4:-1] == ["caught cycle"] * 3, output
    assert all(line.endswith("/true/false") for line in output[1:-4]), output
    groups = []
    traces = 0
    while not received.empty():
        path, mime, raw = received.get_nowait()
        assert mime == "application/json" and b"PRIVATE" not in raw, (mime, path)
        if path == "/collector/v1/traces":
            traces += 1
        else:
            assert path == "/collector/v1/logs", path
            groups.extend(json.loads(raw)["resourceLogs"][0]["scopeLogs"])
    assert traces == 1 and len(groups) == 8, (traces, len(groups))
    group, implicit, reused, explicit, structured, deeper, boundary, largest = groups
    for selected in (implicit, explicit):
        item, = selected["logRecords"]
        assert item["traceId"] == "1" * 32 and item["spanId"] == "2" * 16 and item["flags"] == 1, item
    for selected in (group, reused):
        item, = selected["logRecords"]
        assert not {"traceId", "spanId", "flags"}.intersection(item), item
    data, = structured["logRecords"]
    item = {"key":"k","value":{"arrayValue":{"values":[{"doubleValue":3.5},{}]}}}
    assert data["body"] == {"kvlistValue":{"values":[item, item]}}, data
    assert {a["key"]:a["value"] for a in data["attributes"]} == {
        "binary":{"bytesValue":"AP8="},"typed":{"boolValue":True},"bulk":{"intValue":"-1"}}, data
    deep = boundary["logRecords"][0]["body"]
    assert deeper["logRecords"][0]["body"] == {"arrayValue":{"values":[deep]}}
    for _ in range(63):
        deep, = deep["arrayValue"]["values"]
    assert deep == {"stringValue":"boundary"}
    deep = largest["logRecords"][0]["body"]
    for _ in range(127):
        deep, = deep["arrayValue"]["values"]
    assert deep == {"stringValue":"boundary"}
    assert group["scope"] == {"name":"service", "version":"1"}, group
    assert group["schemaUrl"] == "https://example.org/"
    event, = group["logRecords"]
    assert event["body"] == {"stringValue":"body"} and event["eventName"] == "test", event
    assert event["severityNumber"] == 13 and event["severityText"] == "warn", event
    assert event["timeUnixNano"] == "123000000" and event["observedTimeUnixNano"] == "0", event
    fields = {p["key"]:p["value"] for p in event["attributes"]}
    for name, kind, values in [("labels","string",["abc","日本"]),("counts","int",["-1","2"]),
                               ("flags","bool",[False,True]),("samples","double",[0.5,"NaN"])]:
        assert fields[name] == {"arrayValue":{"values":[{kind+"Value":v} for v in values]}}, fields
    assert fields["bulk"] == {"intValue":str(2**63-1)}, fields
    assert fields["negative"] == {"intValue":"-12"} and fields["typed"] == {"boolValue":False}, fields
    assert fields["id"] == {"intValue":"42"} and fields["key"] == {"stringValue":"v"}, fields
    assert fields["d"] == {"doubleValue":3.5} and fields["b"] == {"boolValue":True}, fields
    assert received.empty()
    print("PASS OTLP application logs, trace contexts, noop, timestamps, typed attributes, cycles and depth 128", flush=True)

run(on)
assert b"--enable-opentelemetry" in run(*endpoint, root/"off.wasm", code=1)
assert b"--allow-outgoing" in run("--allow-outgoing", "", *endpoint, on, code=1)
for invalid in ["https://PRIVATE@" + authority, base + "?PRIVATE", base + "#PRIVATE", "file:///tmp/PRIVATE"]:
    err = run("--otlp-endpoint", invalid, on, code=1)
    assert b"--otlp-endpoint" in err and b"PRIVATE" not in err
assert received.empty()
for options, args, exit_code in [(["--", "--config", config], ["PRIVATE"], 0),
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
spans = []
events = []
while not received.empty():
    item = received.get_nowait()
    if item[0] == "/collector/v1/logs":
        assert b"PRIVATE" not in item[2] and b"/local" not in item[2]
        for group in json.loads(item[2])["resourceLogs"][0]["scopeLogs"]:
            assert group["scope"]["name"] == "web"
            events.extend(group["logRecords"])
    else:
        spans.extend(batch(item))
assert len(events) == (2 if (root/"logs.wasm").exists() else 0), events
for event in events:
    assert event["body"] == {"stringValue":"request"}, event
    assert event["attributes"] == [{"key":"id","value":{"stringValue":"1"}}], event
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
