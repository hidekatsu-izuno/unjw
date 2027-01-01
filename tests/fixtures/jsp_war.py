"""Translate an isolated JSP WAR and optionally check its HTTP responses."""
import http.client
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time
import zipfile

cli = os.environ.get("UNJW_CLI", "target/debug/unjw")
web = '<web-app version="6.1"/>'


def compile_war(war, wasm, inputs, release, config, reject):
    with zipfile.ZipFile(war, "w") as archive:
        archive.writestr("WEB-INF/web.xml", config)
        for path, data in inputs.items():
            archive.writestr(path, data)
    p = subprocess.run([cli, "wasm", "--java-version", str(release), war, "-o", wasm],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if (reject is None and p.returncode) or (reject and (not p.returncode or reject not in p.stdout)):
        raise RuntimeError(f"expected {reject or 'success'} for {list(inputs)}\n{p.stdout}")


def check_http(wasm, expected):
    with tempfile.TemporaryFile() as log:
        server = subprocess.Popen([cli, "run", "--listen", "127.0.0.1:0", wasm],
                                  stdout=log, stderr=subprocess.STDOUT)
        try:
            deadline = time.monotonic() + 90
            while server.poll() is None and time.monotonic() < deadline:
                address = re.search(rb"Serving HTTP on http://127.0.0.1:(\d+)/",
                                    os.pread(log.fileno(), log.tell(), 0))
                if address:
                    break
                time.sleep(0.1)
            else:
                log.seek(0)
                raise RuntimeError(log.read())
            for name, value in expected.items():
                conn = http.client.HTTPConnection("127.0.0.1", int(address[1]), timeout=15)
                try:
                    conn.request("GET", "/" + name)
                    response = conn.getresponse()
                    body = response.read()
                    if response.status != 200 or body != value.encode():
                        raise RuntimeError((name, response.status, body, value.encode()))
                finally:
                    conn.close()
        finally:
            server.terminate()
            server.wait(timeout=10)


def check_war(inputs, release, config=web, reject=None, *, expected=None):
    with tempfile.TemporaryDirectory() as work:
        war, wasm = Path(work) / "app.war", Path(work) / "app.wasm"
        compile_war(war, wasm, inputs, release, config, reject)
        if expected is not None:
            check_http(wasm, expected)
