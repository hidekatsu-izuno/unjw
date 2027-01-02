"""Exercise the packaged Servlet listener with a disposable OS identity."""
from http.client import HTTPResponse, RemoteDisconnected
from pathlib import Path
import hashlib
import json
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


def request(port, path, identity=None):
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
    context.load_verify_locations(cadata=der)
    context.set_alpn_protocols(["http/1.1"])
    context.minimum_version = ssl.TLSVersion.TLSv1_2
    if identity:
        context.load_cert_chain(root / (identity + ".pem"), root / (identity + ".key"))
    with socket.create_connection(("127.0.0.1", port), timeout=15) as tcp:
        with context.wrap_socket(tcp, server_hostname="localhost") as stream:
            assert stream.getpeercert(binary_form=True) == der
            if sys.platform == "darwin":
                assert stream.version() == "TLSv1.2", stream.version()
            stream.sendall(f"GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n".encode())
            response = HTTPResponse(stream)
            response.begin()
            return response.status, response.read()


with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    source = Path("tests/fixtures/ServletClientCertProbe.java").resolve()
    api = Path("servlet-api.jar").resolve()
    subprocess.run(["javac", "--release", "17", "-cp", api, "-d", root, source], check=True)
    with zipfile.ZipFile(root / "probe.war", "w") as archive:
        archive.write(root / "ServletClientCertProbe.class", "WEB-INF/classes/ServletClientCertProbe.class")
        archive.writestr("WEB-INF/web.xml", """<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">
          <servlet><servlet-name>probe</servlet-name><servlet-class>ServletClientCertProbe</servlet-class></servlet>
          <servlet-mapping><servlet-name>probe</servlet-name><url-pattern>/*</url-pattern></servlet-mapping>
          <security-constraint>
            <web-resource-collection><web-resource-name>private</web-resource-name><url-pattern>/private</url-pattern></web-resource-collection>
            <auth-constraint><role-name>reader</role-name></auth-constraint>
          </security-constraint>
          <login-config><auth-method>CLIENT-CERT</auth-method></login-config>
          <security-role><role-name>reader</role-name></security-role>
        </web-app>""")
    for name in ("alice", "other"):
        (root / "client.cnf").write_text(f"""[req]
prompt=no
distinguished_name=dn
x509_extensions=usage
[dn]
CN={name}
[usage]
keyUsage=critical,digitalSignature
extendedKeyUsage=clientAuth
basicConstraints=critical,CA:FALSE
""")
        subprocess.run(["openssl", "req", "-config", "client.cnf", "-newkey", "rsa:2048",
                        "-nodes", "-x509", "-sha256", "-days", "1", "-keyout", name + ".key",
                        "-out", name + ".pem"], cwd=root, check=True)
    alice = ssl.PEM_cert_to_DER_cert((root / "alice.pem").read_text())
    (root / "realm.json").write_text(json.dumps({"certificates": [{
        "sha256": hashlib.sha256(alice).hexdigest(), "name": "alice", "roles": ["reader"]
    }]}))
    subprocess.run([cli, "wasm", "probe.war", "-o", "probe.wasm"],
                   cwd=root, check=True, timeout=180)
    command = [cli, "run", "--listen", "127.0.0.1:0", "--tls-cert", certificate,
               "--tls-client-ca", "alice.pem", "--realm", "realm.json"]
    rejected = subprocess.run(command + ["--tls-key", "forbidden.pem", "probe.wasm"],
                              cwd=root, capture_output=True, timeout=30)
    assert rejected.returncode and b"--tls-key" in rejected.stderr, rejected.stderr
    # A second, valid localhost certificate and matching PEM key exist only
    # in the working directory. Neither the subject nor a local key may
    # substitute for the requested OS identity, even after a failed launch.
    (root / "server.cnf").write_text("""[req]
prompt=no
distinguished_name=dn
x509_extensions=usage
[dn]
CN=localhost
[usage]
subjectAltName=DNS:localhost
extendedKeyUsage=serverAuth
keyUsage=critical,digitalSignature,keyEncipherment
""")
    subprocess.run(["openssl", "req", "-newkey", "rsa:2048", "-nodes", "-x509",
                    "-config", "server.cnf", "-days", "1", "-sha256",
                    "-keyout", "unregistered.key", "-outform", "DER", "-out", "unregistered.der"],
                   cwd=root, check=True)
    unregistered = command.copy()
    unregistered[unregistered.index(certificate)] = "unregistered.der"
    for options, reason in [(["--tls-key", "unregistered.key"], b"--tls-key"),
                            ([], b"OS server identity")]:
        rejected = subprocess.run(unregistered + options + ["probe.wasm"],
                                  cwd=root, capture_output=True, timeout=60)
        assert rejected.returncode and reason in rejected.stderr, rejected.stderr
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
            port = int(match[1])
            assert request(port, "/public") == (200, b"null/null/-/false/-")
            assert request(port, "/private")[0] == 403
            assert request(port, "/metadata", "alice") == (200, b"ok")
            authenticated = request(port, "/private", "alice")
            assert authenticated == (200, b"CLIENT_CERT/alice/alice/true/CN=alice"), authenticated
            try:
                request(port, "/public", "other")
            except (ssl.SSLError, ConnectionError, RemoteDisconnected):
                pass
            else:
                raise AssertionError("untrusted client received HTTP response")
            assert request(port, "/public")[0] == 200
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
