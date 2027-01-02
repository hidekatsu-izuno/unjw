#!/usr/bin/env bash
# Measure server RSS for mixed multipart uploads, excluding the HTTP sender.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api="$repo/jakarta/servlet/jakarta.servlet-api/6.1.0/jakarta.servlet-api-6.1.0.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/app/WEB-INF/classes"
cat >"$work/Upload.java" <<'JAVA'
import java.io.IOException;
import jakarta.servlet.ServletException;
import jakarta.servlet.http.*;

public class Upload extends HttpServlet {
    protected void doPost(HttpServletRequest req, HttpServletResponse res)
            throws IOException, ServletException {
        long bytes = 0;
        int parts = 0;
        for (Part part : req.getParts()) {
            if (part != req.getPart(part.getName())) throw new AssertionError("part identity");
            bytes += part.getSize();
            parts++;
        }
        res.getWriter().print(parts + "/" + bytes);
    }
}
JAVA
javac --release 17 -cp "$api" -d "$work/app/WEB-INF/classes" "$work/Upload.java"
{
    echo '<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">'
    for limit in 8192 67108864; do
        cat <<XML
<servlet>
  <servlet-name>upload$limit</servlet-name><servlet-class>Upload</servlet-class>
  <multipart-config><file-size-threshold>$limit</file-size-threshold></multipart-config>
</servlet>
<servlet-mapping>
  <servlet-name>upload$limit</servlet-name><url-pattern>/upload$limit</url-pattern>
</servlet-mapping>
XML
    done
    echo '</web-app>'
} >"$work/app/WEB-INF/web.xml"
jar cf "$work/app.war" -C "$work/app" .
"$cli" wasm --java-version 25 "$work/app.war" -o "$work/app.wasm"
python3 - "$cli" "$work/app.wasm" <<'PY'
from http.client import HTTPConnection
from pathlib import Path
import os, re, subprocess, sys, tempfile, time

def request(port, threshold, large):
    chunks = []
    sizes = [64, large, 8192, large, 64]
    for i, size in enumerate(sizes):
        chunks.append((f'--boundary\r\nContent-Disposition: form-data; name="p{i}"; '
                       f'filename="p{i}.bin"\r\n\r\n').encode())
        chunks.append(b'x' * size)
        chunks.append(b'\r\n')
    chunks.append(b'--boundary--\r\n')
    conn = HTTPConnection('127.0.0.1', port, timeout=60)
    try:
        conn.request('POST', f'/upload{threshold}', chunks, {
            'Content-Type': 'multipart/form-data; boundary=boundary',
            'Content-Length': str(sum(map(len, chunks))),
        })
        response = conn.getresponse()
        data = response.read()
        if response.status != 200 or data != f'{len(sizes)}/{sum(sizes)}'.encode():
            raise RuntimeError((response.status, data[:512]))
    finally:
        conn.close()

def measure(threshold, large):
    with tempfile.TemporaryFile() as log:
        proc = subprocess.Popen([sys.argv[1], 'run', '--listen', '127.0.0.1:0', sys.argv[2]],
                                stdout=log, stderr=subprocess.STDOUT)
        try:
            deadline = time.monotonic() + 120
            while proc.poll() is None and time.monotonic() < deadline:
                output = os.pread(log.fileno(), log.tell(), 0)
                match = re.search(rb'Serving HTTP on http://127.0.0.1:(\d+)/', output)
                if match:
                    break
                time.sleep(0.1)
            else:
                raise RuntimeError(os.pread(log.fileno(), log.tell(), 0))
            port = int(match[1])
            def peak():
                status = Path(f'/proc/{proc.pid}/status').read_text()
                return int(re.search(r'VmHWM:\s+(\d+) kB', status)[1])
            request(port, threshold, 4096)
            before = peak()
            request(port, threshold, large)
            print(threshold, large, before, peak(), sep='\t', flush=True)
        finally:
            proc.terminate()
            try:
                proc.wait(10)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait()

print('threshold B\tlarge part B\twarm peak KiB\tpeak KiB', flush=True)
measure(8192, 4096)  # prime the AOT cache in a separate server
for run in range(3):
    for large in (1 << 20, 16 << 20):
        for limit in ((8192, 1 << 26) if run % 2 == 0 else (1 << 26, 8192)):
            measure(limit, large)
PY
