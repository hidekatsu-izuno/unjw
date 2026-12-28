#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
javac --release 17 -cp "$api" -d "$work/classes" tests/fixtures/RestMultipartProbe.java
jar cfe "$work/app.jar" RestMultipartProbe -C "$work/classes" .
python3 -u - "$work/app.jar" <<'PYTHON'
from email.parser import BytesParser
from email.policy import default
import http.server, sys, subprocess, threading
seen = []
class Handler(http.server.BaseHTTPRequestHandler):
    def send(self, media, body):
        self.send_response(200)
        self.send_header("Content-Type",media)
        self.send_header("Content-Length",str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def do_POST(self):
        media = self.headers["Content-Type"]
        body = self.rfile.read(int(self.headers["Content-Length"]))
        seen.append(self.path)
        message = BytesParser(policy=default).parsebytes(b"Content-Type: "+media.encode()+b"\r\n\r\n"+body)
        boundary = message.get_boundary()
        assert boundary and (boundary=="X") == (len(seen)==1), media
        parts = list(message.iter_parts())
        assert len(parts)==4, body
        assert [p.get_param("name",header="content-disposition") for p in parts]==["tag","tag","upload","token"]
        assert parts[0].get_all("X-Tag")==["one","two"]
        assert parts[0].get_content()=="café"
        assert parts[3]["X-Codec"]=="token" and parts[3].get_payload(decode=True)==b"payload"
        assert parts[2].get_filename()=="a;b.bin"
        assert parts[2].get_payload(decode=True)==b"\0\xff\r\n--XYZ\0"
        self.send('multipart/form-data; boundary="'+boundary+'"',b"preamble\r\n"+body+b"epilogue")
    def do_GET(self):
        seen.append(self.path)
        self.send({"/truncated":"multipart/form-data;boundary=X",
                   "/missing":"multipart/form-data","/wrong":"text/plain;boundary=X"}[self.path],
                  b'--X\r\nContent-Disposition: form-data; name="bad"\r\n\r\nunfinished')
with http.server.HTTPServer(("127.0.0.1",0), Handler) as server:
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    host = "127.0.0.1:%d" % server.server_port
    result = subprocess.check_output(["target/debug/unjw","run","--java-version","25","--allow-outgoing",host,
                                      sys.argv[1],"--","http://"+host], text=True, timeout=240)
    server.shutdown()
    thread.join()
    assert result.strip() == "ok", result
    assert seen == ["/","/","/truncated","/missing","/wrong"], seen
    print("PASS REST multipart boundaries, binary data, repeated fields, buffering and invalid framing")
PYTHON
