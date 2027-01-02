"""Exercise the packaged Servlet listener with a disposable OS identity."""
from http.client import HTTPResponse
from pathlib import Path
import os
import re
import socket
import ssl
import subprocess
import sys
import tempfile
import time
import zipfile

cli = Path("target/debug/unjw.exe" if os.name == "nt" else "target/debug/unjw").resolve()
certificate = Path("identity.cer").resolve()
der = certificate.read_bytes()
context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
context.load_verify_locations(cadata=der)
context.set_alpn_protocols(["http/1.1"])
context.minimum_version = ssl.TLSVersion.TLSv1_2
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    with zipfile.ZipFile(root / "probe.war", "w") as archive:
        archive.writestr("WEB-INF/web.xml",
            '<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1"/>')
        archive.writestr("probe.txt", b"native tls")
    subprocess.run([cli, "wasm", "probe.war", "-o", "probe.wasm"],
                   cwd=root, check=True, timeout=180)
    command = [cli, "run", "--listen", "127.0.0.1:0", "--tls-cert", certificate]
    rejected = subprocess.run(command + ["--tls-key", "forbidden.pem", "probe.wasm"],
                              cwd=root, capture_output=True, timeout=30)
    assert rejected.returncode and b"--tls-key" in rejected.stderr, rejected.stderr
    log = root / "server.log"
    with log.open("wb") as output:
        proc = subprocess.Popen(command + ["probe.wasm"], cwd=root,
                                stdout=output, stderr=output)
        try:
            for _ in range(900):
                match = re.search(rb"https://127\.0\.0\.1:(\d+)/", log.read_bytes())
                if match or proc.poll() is not None:
                    break
                time.sleep(0.2)
            assert match, log.read_bytes()
            with socket.create_connection(("127.0.0.1", int(match[1])), timeout=15) as tcp:
                with context.wrap_socket(tcp, server_hostname="localhost") as stream:
                    assert stream.getpeercert(binary_form=True) == der
                    if sys.platform == "darwin":
                        assert stream.version() == "TLSv1.2", stream.version()
                    stream.sendall(b"GET /probe.txt HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                    response = HTTPResponse(stream)
                    response.begin()
                    assert response.status == 200, response.status
                    assert response.read() == b"native tls"
                    print("Servlet HTTPS", stream.version(), stream.cipher()[0])
        except Exception:
            print(log.read_text(errors="replace"), file=sys.stderr)
            raise
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()
