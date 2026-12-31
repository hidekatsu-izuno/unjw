#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) != Linux ]]; then echo "SKIP Linux /proc signal masks"; exit 0; fi
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/web/WEB-INF/classes"
javac -source 17 -target 17 -cp "$repo/jakarta/servlet/jakarta.servlet-api/6.1.0/*" \
    -d "$work/web/WEB-INF/classes" tests/fixtures/ServletSignalProbe.java \
    2>"$work/javac.log" || { cat "$work/javac.log" >&2; exit 1; }
cat >"$work/web/WEB-INF/web.xml" <<'XML'
<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.0">
  <servlet><servlet-name>signal</servlet-name><servlet-class>ServletSignalProbe</servlet-class></servlet>
  <servlet-mapping><servlet-name>signal</servlet-name><url-pattern>/signal</url-pattern></servlet-mapping>
</web-app>
XML
jar cf "$work/web.war" -C "$work/web" .
"$cli" wasm --java-version 25 "$work/web.war" -o "$work/web.wasm"
python3 - "$cli" "$work/web.wasm" <<'PY'
import http.client
import os
import re
import signal
import subprocess
import sys
import tempfile
import time

def dispositions(pid):
    mask = sum(1 << (sig-1) for sig in (signal.SIGUSR1, signal.SIGUSR2, signal.SIGTERM, signal.SIGINT))
    with open(f"/proc/{pid}/status") as status:
        return {line.split()[0]: int(line.split()[1], 16) & mask for line in status
                if line.startswith(("SigCgt:", "SigIgn:"))}

with tempfile.TemporaryFile() as log:
    proc = subprocess.Popen([sys.argv[1], "run", "--listen", "127.0.0.1:0", sys.argv[2]],
                            stdout=log, stderr=subprocess.STDOUT)
    try:
        deadline = time.monotonic()+90
        while proc.poll() is None and time.monotonic()<deadline:
            match = re.search(rb"Serving HTTP on http://127\.0\.0\.1:(\d+)/", os.pread(log.fileno(),65536,0))
            if match:
                break
            time.sleep(0.05)
        else:
            raise AssertionError(os.pread(log.fileno(),65536,0))
        before = dispositions(proc.pid)
        for _ in range(2):
            conn = http.client.HTTPConnection("127.0.0.1", int(match[1]), timeout=15)
            try:
                conn.request("GET","/signal")
                response = conn.getresponse()
                result = response.status, response.read()
                if result != (200,b"guest"):
                    raise AssertionError((result,os.pread(log.fileno(),65536,0)))
                if dispositions(proc.pid) != before:
                    raise AssertionError("a guest changed the server's signal handlers")
            finally:
                conn.close()
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()
PY
echo "PASS ServletSignalProbe"
