"""Compare WAR responses with Tomcat using isolated loopback servers."""
import base64
import contextlib
import hashlib
import json
import http.client
from email.utils import parsedate_to_datetime
import os
import pathlib
import re
import socket
import ssl
import subprocess
import sys
import tempfile
import time
from urllib.parse import quote


def import_fixture():
    # The two runtimes and the reference server read the same loopback URL.
    import atexit
    from http.server import BaseHTTPRequestHandler, HTTPServer
    from threading import Thread

    class Resource(BaseHTTPRequestHandler):
        def do_GET(self):
            path, _, query = self.path.partition("?")
            content = "東京:" + query
            media = 'text/plain; charset="UTF-8"'
            if path == "/long":
                content += "a" * 9000
            if path == "/latin":
                content, media = "café", "text/plain"
            if path == "/override":
                media = "text/plain; charset=US-ASCII"
            data = content.encode("latin-1" if path == "/latin" else "utf-8")
            self.send_response(404 if path == "/missing" else 200)
            self.send_header("Content-Type", media)
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def log_message(self, *args):
            pass

    server = HTTPServer(("127.0.0.1", 0), Resource)
    Thread(target=server.serve_forever, daemon=True).start()
    atexit.register(server.server_close)
    atexit.register(server.shutdown)
    return server.server_port


def context_failure_events(output):
    return re.findall(rb"^context-failure ([\w-]+ [\w-]+)$", output, re.M)


context_failure_start = [
    b"construct dynamic", b"construct tail", b"construct first", b"construct last",
    b"initialize first", b"initialize last", b"initialize dynamic", b"initialize tail",
]
context_failure_stop = [b"destroy tail", b"destroy dynamic", b"destroy last", b"destroy first"]


@contextlib.contextmanager
def server(command, env=None, *, startup_timeout=90):
    with tempfile.TemporaryFile() as log:
        controlled_stop = (context_listener_failure_probe or lifecycle_probe or jsp_hooks) and command[0] == "java"
        process = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT, env=env,
                                   stdin=subprocess.PIPE if controlled_stop else None)
        try:
            deadline = time.monotonic() + startup_timeout
            while time.monotonic() < deadline and process.poll() is None:
                output = os.pread(log.fileno(), log.tell(), 0)
                match = re.search(rb"Serving HTTP on https?://127.0.0.1:(\d+)/", output)
                if match:
                    try:
                        yield int(match[1])
                    except Exception:
                        log.seek(0)
                        output = log.read().decode(errors="replace")
                        # Jasper may report only ClassNotFoundException on later
                        # requests. Preserve the first translation failure too.
                        if pages_probe and len(output) > 4000:
                            for message in dict.fromkeys(re.findall(r"^SEVERE: .*", output, re.M)):
                                print(message[:500], file=sys.stderr)
                            first = max(0, output.find("SEVERE:"))
                            print(output[first:first + 2400], file=sys.stderr)
                        print(output[-4000:], file=sys.stderr)
                        raise
                    return
                time.sleep(0.1)
            log.seek(0)
            detail = log.read().decode(errors="replace")
            if process.poll() is None:
                raise TimeoutError(f"{command[0]} did not start in {startup_timeout}s\n{detail}")
            raise RuntimeError(f"{command[0]} exited with {process.returncode}\n{detail}")
        finally:
            if controlled_stop:
                process.stdin.close()
            else:
                process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
            if jsp_hooks and sys.exc_info()[0] is None:
                log.seek(0)
                events = re.findall(rb"unjw-page-hook (init|service|destroy)", log.read())
                if events != [b"init"] + [b"service"] * jsp_hooks + [b"destroy"]:
                    raise RuntimeError(f"{command[0]} generated JSP lifecycle: {events}")
                print(f"PASS {command[0]} JSP declaration lifecycle")
            if lifecycle_probe and sys.exc_info()[0] is None:
                log.seek(0)
                events = re.findall(rb"lifecycle-stop ([a-z-]+)", log.read())
                expected_stop = [b"gate-end", b"context-end"] if options == ["--lifecycle-complete"] else [
                    b"gate-end", b"filter-end", b"context-end", b"listener-end"]
                if events != expected_stop:
                    raise RuntimeError(f"{command[0]} lifecycle shutdown order: {events}, expected {expected_stop}")
            if dynamic_availability and sys.exc_info()[0] is None:
                log.seek(0)
                events = re.findall(rb"unavailable-((?:supplied-)?(?:destroy|release))", log.read())
                if events != [b"destroy", b"release", b"supplied-destroy"]:
                    raise RuntimeError(f"Unexpected permanent servlet cleanup: {events}")
            if servlet_probe and sys.exc_info()[0] is None:
                log.seek(0)
                output = log.read()
                for action in (b"destroy", b"release"):
                    names = re.findall(rb"servlet-" + action + rb" (\w+)", output)
                    if sorted(names) != [b"eager", b"lazy", b"supplied"]:
                        raise RuntimeError(f"Servlet shutdown failed: {output[-1500:]}")
            if filter_probe and sys.exc_info()[0] is None:
                log.seek(0)
                output = log.read()
                for action in (b"destroy", b"release"):
                    names = re.findall(rb"filter-" + action + rb" (\w+):", output)
                    if sorted(names) != [b"declared", b"instance", b"named", b"type"]:
                        raise RuntimeError(f"Filter shutdown failed: {output[-1500:]}")
            if listener_probe and sys.exc_info()[0] is None:
                log.seek(0)
                output = log.read()
                stopped = re.findall(rb"listener-stop (\w+)", output)
                if stopped != [b"context", b"named"]:
                    raise RuntimeError(f"Listener shutdown failed: {output[-1500:]}")
            if listener_context_probe and sys.exc_info()[0] is None:
                log.seek(0)
                stopped = re.findall(rb"listener-context-stop (.*)", log.read())
                if stopped != [b"second:true", b"programmatic:true:restricted", b"declared:true:false:true"]:
                    raise RuntimeError(f"Listener context shutdown failed: {stopped}")
            if context_listener_failure_probe and sys.exc_info()[0] is None:
                log.seek(0)
                output = log.read()
                events = context_failure_events(output)
                if events != context_failure_start + [b"servlet initialized"] + context_failure_stop:
                    raise RuntimeError(f"Context listener shutdown events differ: {events}")
                if b"probe-destroy-first" not in output or b"probe-destroy-dynamic" not in output:
                    raise RuntimeError(f"Missing contextDestroyed diagnostics: {output[-3000:]}")
                if command[0] == cli and process.returncode != 0:
                    raise RuntimeError(f"Listener failure escaped shutdown: {output[-3000:]}")


def check_static_connection(port, prefix):
    """Static and dynamic requests share a connection, never response metadata."""
    path = prefix + "/example.txt"
    body = b"static content"
    with contextlib.closing(http.client.HTTPConnection("127.0.0.1", port, timeout=10)) as client:
        client.connect()
        socket = client.sock

        def send(method, target, status, **headers):
            client.request(method, target, headers=headers)
            reply = client.getresponse()
            data = reply.read()
            assert client.sock is socket, (method, target, "connection closed")
            assert reply.status == status, (method, target, reply.status, data)
            return reply.headers, data

        initial, data = send("GET", path, 200)
        assert data == body and initial["ETag"] and initial["Accept-Ranges"] == "bytes"
        head, data = send("HEAD", path, 200)
        assert not data and int(head["Content-Length"]) == len(body)
        partial, data = send("GET", path, 206, Range="bytes=1-4")
        assert data == body[1:5] and partial["Content-Range"] == f"bytes 1-4/{len(body)}"
        _, data = send("GET", path, 304, **{"If-None-Match": initial["ETag"]})
        assert not data
        send("GET", prefix + "/api/start?x=1", 200)
        final, data = send("GET", path, 200)
        assert data == body and "Content-Range" not in final
        for name in ("Content-Type", "Content-Length", "ETag", "Last-Modified"):
            assert initial[name] == head[name] == final[name], name


def request_identities(port):
    # Compare relationships, since the spelling of IDs is container-specific.
    rows = []
    for paths in (("/remember", "/inspect", "/forward", "/async"), ("/inspect",)):
        connection = http.client.HTTPConnection("127.0.0.1", port, timeout=15)
        try:
            for path in paths:
                connection.request("GET", path)
                reply = connection.getresponse()
                row = reply.read().decode().strip().split("|")
                if reply.status != 200 or len(row) != 15:
                    raise AssertionError((path, reply.status, row))
                rows.append(row)
        finally:
            connection.close()
    ids = {row[0] for row in rows}
    if len(ids) != len(rows) or "" in ids:
        raise AssertionError(f"expected distinct request IDs: {rows}")
    saved = rows[0][1]
    if not saved or any(row[9] != saved or (row[1] == saved) != (i < 4)
                        for i, row in enumerate(rows)):
        raise AssertionError(f"connection ID changed on reuse or survived reconnect: {rows}")
    return [(row[2:9], row[10:]) for row in rows]


def request(port, method, path):
    if options == ["--request-identity"]:
        return request_identities(port)
    # Creating three defining loaders can include cold Wasmtime compilation.
    timeout = 120 if options == ["--library-loader"] else 10
    # The JDBC fixture creates several proxy classes on the first request.
    if pages_probe and path.startswith("/objects?sql="):
        timeout = 120
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=timeout)
    try:
        reply = None
        if path == "/temporary/resume":
            time.sleep(1.1)
            path = "/temporary"
        if async_io_handoff_probe and path.startswith("/begin/read"):
            connection.putrequest(method, path)
            connection.putheader("Content-Length", "3")
            connection.endheaders(b"a")
            if path == "/begin/read-blocking":
                # The target flushes before it reads the rest of the request.
                reply = connection.getresponse()
            else:
                time.sleep(0.2)
            connection.send(b"bc")
        elif pages_probe and path.startswith(("/objects?date=", "/bundleLocale.jsp?languages=", "/formatLocale.jsp?languages=")):
            lang = path.split("=", 1)[1].split("&", 1)[0]
            connection.request(method, path, headers={"Accept-Language": lang} if lang else {})
        elif pages_probe and path.startswith("/requestEncoding.jsp"):
            mode = path.partition("?")[2]
            headers = {"Content-Type": "application/x-www-form-urlencoded"}
            if mode in ("existing", "override"):
                headers["Content-Type"] += "; charset=ISO-8859-1"
            if mode in ("explicit", "override"):
                headers["encoding"] = "UTF-8"
            if mode in ("saved", "existing"):
                headers["saved"] = "UTF-8"
            if mode == "invalid":
                headers["encoding"] = "not-a-character-set"
            connection.request(method, path, headers=headers, body=b"q=%C3%A9")
        elif pages_probe and path.startswith(("/arguments.jsp?utf8=1", "/argumentsBody.jsp?utf8=1")):
            connection.request(method, path, headers={"Content-Type": "text/plain; charset=UTF-8"}, body=b"")
        elif pages_probe and path in jsp_cookie_headers:
            connection.putrequest(method, path)
            for value in jsp_cookie_headers[path]:
                connection.putheader("Cookie", value)
            connection.endheaders()
        elif pages_probe and path.startswith("/dynamicScope.jsp"):
            connection.putrequest(method, path)
            connection.putheader("X-Test", "first")
            connection.putheader("X-Test", "second")
            connection.endheaders()
        elif pages_probe:
            connection.request(method, path, headers={"X-Test": "example"}, body=b"")
        elif roles_probe or security_probe:
            target, user = path
            headers = {}
            if user is not None:
                auth = base64.b64encode((user + ":fixture").encode()).decode()
                headers["Authorization"] = "Basic " + auth
            connection.request(method, target, headers=headers)
        elif options == ["--locales"]:
            target, *fields = path
            connection.putrequest(method, target)
            for field in fields:
                connection.putheader("Accept-Language", field)
            connection.endheaders()
        elif session_cookie_order_probe and path.endswith("/duplicates"):
            connection.request("GET", "/session-cookie-order/session-first")
            seed = connection.getresponse()
            seed.read()
            session = seed.getheader("Set-Cookie").split(";", 1)[0]
            connection.request(method, path, headers={"Cookie": f"JSESSIONID=old; {session}; JSESSIONID=last"})
        elif session_cookie_order_probe and path.endswith("/stale"):
            connection.request(method, path, headers={"Cookie": "JSESSIONID=old; JSESSIONID=last"})
        elif date_headers_probe:
            target, *fields = path
            connection.putrequest(method, target)
            for field in fields:
                connection.putheader("X-Probe-Date", field)
            connection.endheaders()
        elif fixed_length_probe:
            connection.request(method, path, headers={"Connection": "close"})
        elif upload_probe and method == "POST":
            body = (b'--upload-boundary\r\nContent-Disposition: form-data; name="note"\r\n\r\n'
                    b'\xc3\xa9\xed\xa0\x80Z\r\n'
                    b'--upload-boundary\r\nContent-Disposition: form-data; name="upload"; filename="data.bin"\r\n'
                    b'Content-Type: application/octet-stream\r\n\r\n\x00\x7f\xff\r\n--upload-boundary--\r\n')
            connection.request(method, path, body=body,
                               headers={"Content-Type": "multipart/form-data; boundary=upload-boundary"})
        elif mounted:
            connection.request(method, path)
        elif options == ["--http-methods"]:
            headers = {"X-Rewrite-Method": "yes"} if "rewrite" in path else {}
            connection.request(method, path, body=b"body" if method in ("POST", "PATCH") else b"",
                               headers=headers)
            reply = connection.getresponse()
            body = reply.read()
            return (reply.status, reply.getheader("X-Options"), reply.getheader("X-Head"),
                    body if reply.status < 400 else None)
        elif options == ["--parameters"] and method == "GET":
            connection.request(method, path)
        elif options == ["--parameters"]:
            connection.request(method, path + "?first=1&item=query&item=%C3%A9",
                               body=b"item=form&third=3&item=%C3%A9",
                               headers={"Content-Type": "application/x-www-form-urlencoded"})
        else:
            connection.request(method, path + "?x=42", body=b"")
        if reply is None:
            reply = connection.getresponse()
        if default_mapping_probe or event_source_probe or scope_attribute_failure_probe or session_binding_failure_probe or context_listener_failure_probe:
            return (reply.status, reply.read())
        if options == ["--default-missing"]:
            return (reply.status, reply.getheader("X-Static"), reply.read())
        if options == ["--default-redispatch"]:
            return (reply.status, reply.getheader("X-Static"), reply.getheader("X-Error"), reply.read())
        if date_headers_probe or writer_surrogate_probe:
            return (reply.status, reply.read())
        if response_reset_probe:
            cookies = sorted(value.split("=", 1)[0] for value in reply.headers.get_all("Set-Cookie", []))
            return (reply.status, cookies, reply.read())
        if session_cookie_order_probe:
            cookies = [re.sub(r"^JSESSIONID=[0-9a-fA-F]{32}(?=;|$)", "JSESSIONID=current", value)
                       for value in reply.headers.get_all("Set-Cookie", [])]
            return (reply.status, cookies, reply.read())
        if header_octets_probe:
            names = ("X-Bytes", "X-Mixed", "X-Outside", "X-Replaced", "X-Whitespace", "Set-Cookie")
            fields = tuple(tuple(value.encode("latin1") for value in reply.headers.get_all(name, []))
                           for name in names)
            return (reply.status, fields, reply.read())
        # Containers render different default error pages for private WAR entries.
        if path in private_paths:
            if reply.status != 404:
                raise AssertionError(f"{path} returned HTTP {reply.status}, expected 404")
            reply.read()
            return (reply.status,)
        try:
            body = reply.read()
            complete = True
        except http.client.IncompleteRead as error:
            body = error.partial
            complete = False
        if options == ["--mime-types"]:
            return (reply.status, reply.getheader("Content-Type"), body)
        if fixed_length_probe:
            return (reply.status, reply.getheader("Content-Length"), body, complete)
        if mounted:
            location = reply.getheader("Location")
            if location:
                location = location.removeprefix(f"http://127.0.0.1:{port}")
            cookie = re.search(r"Path=([^;]+)", reply.getheader("Set-Cookie", ""))
            return (reply.status, location, cookie[1] if cookie else None, body if reply.status in (200, 409) else None)
        if pages_probe and path == "/urlSession.jsp":
            cookie = re.search(r"JSESSIONID=([^;]+)", reply.getheader("Set-Cookie", ""))
            if not cookie or body.count(cookie[1].encode()) != 1:
                raise RuntimeError(f"Expected the current session ID in one URL: {body}")
            body = body.replace(cookie[1].encode(), b"SESSION")
        if pages_probe and reply.status == 302:
            location = reply.getheader("Location", "").removeprefix(f"http://127.0.0.1:{port}")
            return (reply.status, location, body)
        if pages_probe:
            return (reply.status, reply.getheader("Content-Type"), body, reply.getheader("Allow"))
        if security_probe and reply.status == 302:
            return (reply.status, reply.getheader("Location"))
        if request_listener_failure_probe or request_attribute_failure_probe:
            if reply.status == 500 and b"Internal Server Error" in body:
                body = b"default error report"
            header = "X-Attribute-Result" if request_attribute_failure_probe else "X-Before-Listener"
            return (reply.status, reply.getheader(header), body, complete)
        if roles_probe or lifecycle_probe or security_probe or listener_probe or listener_context_probe or filter_probe or servlet_probe:
            # Compare custom success bodies, not container-specific error pages.
            return (reply.status, body if reply.status == 200 else None)
        reusable = False
        if complete and not reply.will_close:
            original = connection.sock
            try:
                connection.request("GET", "/ok")
                check = connection.getresponse()
                reusable = connection.sock is original and check.read() == b"ok\n"
            except (OSError, http.client.IncompleteRead):
                pass
        retry = reply.getheader("Retry-After")
        if retry and availability_probe:
            remaining = parsedate_to_datetime(retry).timestamp() - time.time()
            seconds = {"/temporary": 1, "/retry": 1, "/lazy": 30}[path]
            if not seconds - 5 <= remaining <= seconds + 1:
                raise AssertionError((path, retry, remaining))
        return (reply.status, reply.getheader("X-Original"), reply.getheader("X-Page"),
                reply.getheader("Content-Type"), reply.getheader("Content-Length"),
                reply.getheader("Connection"), body, complete, reusable, retry is not None)
    finally:
        connection.close()


def tls_attribute_cases(port, secure, certificate, legacy):
    paths = ("/tls", "/forward", "/async")
    dispatches = ("REQUEST", "FORWARD", "ASYNC")
    curl = ["curl", "--noproxy", "*", "--silent", "--show-error", "--max-time", "10",
            "--header", "X-Forwarded-Proto: https",
            "--header", "jakarta.servlet.request.secure_protocol: spoofed",
            "--write-out", "%{http_code} %{http_version} %{num_connects}\n"]
    modes = (
        (["--http1.1", "--tlsv1.2", "--tls-max", "1.2", "--ciphers", "ECDHE-RSA-AES128-GCM-SHA256"],
         "1.1", "TLSv1.2 TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256 128"),
        (["--http2", "--tlsv1.3", "--tls13-ciphers", "TLS_AES_256_GCM_SHA384"],
         "2", "TLSv1.3 TLS_AES_256_GCM_SHA384 256"),
    ) if secure else ((["--http1.1"], "1.1", "null null null"),)
    for flags, version, tls in modes:
        origin = f"{'https' if secure else 'http'}://127.0.0.1:{port}"
        command = curl + flags + (["--cacert", certificate] if secure else [])
        output = subprocess.check_output(command + [origin + path for path in paths], text=True)
        lines = output.splitlines()
        if len(lines) != len(paths) * 6:
            raise AssertionError(output)
        ids = []
        for index, dispatch in enumerate(dispatches):
            protocol = "HTTP/2.0" if version == "2" else "HTTP/1.1"
            present = "true" if secure else "false"
            actual = lines[index * 6:index * 6 + 6]
            identity = actual[4]
            expected = [
                f"{dispatch} {protocol} {present}",
                ("null " + tls.split(" ", 1)[1]) if legacy else tls,
                f"{'false' if legacy else present} {present} {present} {present} true",
                "true true",
                identity if secure else "null",
                f"200 {version} {int(index == 0)}",
            ]
            if actual != expected or (secure and not re.fullmatch("[0-9a-f]{64}", identity)):
                raise AssertionError((origin, flags, expected, actual))
            ids.append(identity)
        if len(set(ids)) != 1:
            raise AssertionError("SSL session ID changed on the same connection")


def resumed_tls_sessions(port, certificate):
    for version in (ssl.TLSVersion.TLSv1_2, ssl.TLSVersion.TLSv1_3):
        context = ssl.create_default_context(cafile=str(certificate))
        context.minimum_version = context.maximum_version = version
        session = None
        for resumed in (False, True):
            with socket.create_connection(("127.0.0.1", port), timeout=10) as tcp:
                with context.wrap_socket(tcp, server_hostname="127.0.0.1", session=session) as stream:
                    stream.sendall(b"GET /tls HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
                    reply = http.client.HTTPResponse(stream)
                    reply.begin()
                    body = reply.read().decode().splitlines()
                    if reply.status != 200 or stream.session_reused != resumed:
                        raise AssertionError((version, resumed, stream.session_reused, reply.status, body))
                    session = stream.session
                    # In TLS 1.2 the client and server use the same negotiated ID.
                    if version == ssl.TLSVersion.TLSv1_2 and body[-1] != session.id.hex():
                        raise AssertionError((body[-1], session.id.hex()))
                    stream.unwrap()


work, classpath, cli, *options = sys.argv[1:]
standard_locales = options == ["--standard-locales"]
locale_limit = int(options[1]) if options[:1] == ["--max-accept-languages"] else None
if standard_locales or locale_limit is not None:
    options = ["--locales"]
async_access_probe = options in (["--async-access"], ["--legacy-async-access"])
async_timeout_probe = options == ["--async-timeout"]
async_io_handoff_probe = options == ["--async-io-handoff"]
header_octets_probe = options in (["--header-octets"], ["--legacy-header-octets"])
date_headers_probe = options in (["--date-headers"], ["--legacy-date-headers"])
response_reset_probe = options in (["--response-reset"], ["--legacy-response-reset"])
writer_surrogate_probe = options in (["--writer-surrogates"], ["--legacy-writer-surrogates"])
session_cookie_order_probe = options in (["--session-cookie-order"], ["--legacy-session-cookie-order"])
fixed_length_probe = options in (["--fixed-length"], ["--legacy-fixed-length"])
default_mapping_probe = options in (["--default-mapping"], ["--legacy-default-mapping"])
event_source_probe = options in (["--event-source"], ["--legacy-event-source"])
mounted = options in (["--context-path"], ["--context-utf8"])
jsp_hooks = False
pages_probe = options in (["--jsp-pages"], ["--jsp-script"], ["--jsp-only"], ["--jsp-tags"], ["--jsp-el"], ["--jsp-jstl-api"])
jsp_file_probe = options in (["--dynamic-jsp-file"], ["--legacy-jsp-file"])
dynamic_availability = options in (["--dynamic-unavailable"], ["--legacy-unavailable"])
availability_probe = dynamic_availability or options == ["--unavailable"]
servlet_probe = options in (["--dynamic-servlets"], ["--legacy-servlets"], ["--startup-servlets"])
filter_probe = options in (["--dynamic-filters"], ["--legacy-filters"])
listener_probe = options in (["--dynamic-listeners"], ["--legacy-listeners"])
listener_context_probe = options in (["--dynamic-listener-context"], ["--legacy-listener-context"],
                                    ["--servlet5-listener-context"], ["--servlet5-on6-listener-context"])
context_listener_failure_probe = bool(options) and options[0] in (
    "--context-listener-failure", "--legacy-context-listener-failure")
request_listener_failure_probe = options in (["--request-listener-failure"], ["--legacy-request-listener-failure"])
request_attribute_failure_probe = options in (["--request-attribute-failure"], ["--legacy-request-attribute-failure"])
scope_attribute_failure_probe = options in (["--scope-attribute-failure"], ["--legacy-scope-attribute-failure"])
session_binding_failure_probe = options in (["--session-binding-failure"], ["--legacy-session-binding-failure"])
security_probe = options in (["--dynamic-security"], ["--legacy-security"])
roles_probe = options in (["--declare-roles"], ["--legacy-roles"])
lifecycle_probe = options in (["--lifecycle"], ["--lifecycle-complete"], ["--lifecycle-xml"])
private_paths = ()
root = pathlib.Path(work)
if options in (["--tls-attributes"], ["--legacy-tls-attributes"]):
    legacy = options == ["--legacy-tls-attributes"]
    certificate = root / "cert.pem"
    key = root / "key.pem"
    reference = ["java", "-cp", classpath, "ServletReferenceServer", root / "tomcat", root / "app.war"]
    runtime = [cli, "run", "--listen", "127.0.0.1:0"]
    for secure in (False, True):
        reference_flags = ["--tls", certificate, key] if secure else []
        runtime_flags = ["--tls-cert", certificate, "--tls-key", key] if secure else []
        with server(reference + reference_flags) as port:
            tls_attribute_cases(port, secure, certificate, legacy)
        for artifact in ("app.wasm", "app.component.wasm"):
            with server(runtime + runtime_flags + [root / artifact]) as port:
                tls_attribute_cases(port, secure, certificate, legacy)
                if secure:
                    resumed_tls_sessions(port, certificate)
            if secure:
                print(f"PASS {artifact} (6 TLS requests, TLS 1.2/1.3 session resumption)")
            else:
                print(f"PASS {artifact} (3 plain requests)")
    sys.exit(0)

paths = ["/servlet/" + variant for variant in [
    "empty", "explicit-zero", "writer", "stream", "fixed", "closed", "already-error", "page-throw",
    "precommit/page-throw-empty", "precommit/status/page-throw", "precommit/page-throw",
    "precommit/fixed", "precommit", "precommit-stream", "precommit-empty",
    "precommit-error", "precommit-sent-error", "precommit-send-only",
]] + ["/filter/writer", "/filter/stream", "/ok"]
paths += [f"/status/{code}" for code in (400, 404, 408, 409, 411, 413, 414, 418, 500, 501, 502, 503)]
cases = [(method, path) for method in ("POST", "HEAD") for path in paths]
if options == ["--locales"]:
    ten = "ar;q=0.1,en,zh-Hant-TW,fr,de,it,es,ja,ko,pt"
    cases = [("GET", fields) for fields in (
        ("/locale", "fr-CA,ja;q=0.9,en;q=0.5"),
        ("/locale", ten),
        ("/locale", ten + ",nl,pl"),
        ("/locale?enumeration", ten, "nl,pl"),
        ("/locale?wrapper", ten + ",nl;q=0.2"),
        ("/locale?override", ten + ",nl"),
        ("/locale", "fr;q=0,de;q=bogus," + ten),
        ("/locale", "en," * 10 + "ja"),
        ("/locale", "zh-Hans-CN,es-419,he-IL,*"),
        ("/locale", "de;q=0.4501,en;q=0.4509,fr;q=1.1,id;q=0.8"),
        ("/locale", "fr en;q=0.2,ja;q=0.5"),
        ("/locale", "es\tfr  de ; q = 0.3,ja;q=0.4"),
        ("/locale", "fr;q=0.3 en,ja,ko;q=0.9,es/pt"),
        ("/locale", "ja;q=0.1", "ko;q=0.1", "en,fr"),
        ("/locale", "fr;q=0,es;q=bad"),
        ("/locale",),
        ("/locale", "en-US-posix,en-GB-oed,ja-JP-u-ca-japanese"),
    )]
    if locale_limit is not None:
        cases = [("GET", fields) for fields in (
            ("/locale", "fr-CA,ja;q=0.9"),
            ("/locale?enumeration", "es;q=0.1", "fr;q=0.5,ja,de"),
            ("/locale?wrapper", "fr;q=0,de;q=bad," + ten + ",nl,pl"),
            ("/locale?override", ten),
            ("/locale", "fr;q=0"),
            ("/locale",),
        )]
    if standard_locales:
        cases.extend([
            ("GET", ("/locale?wrapper", "zh-Hant-TW-u-nu-hanidec", "sr-Latn-RS;q=0.8")),
            ("GET", ("/locale", "i-klingon,zh-cmn-Hans-CN,en-US-x-lvariant-POSIX")),
            ("GET", ("/locale", "und-GB,x-private,fr-FR-u-attr-nu-latn-ca-gregory")),
        ])

if default_mapping_probe:
    cases = [("GET", "/mapping/child")]

if event_source_probe:
    cases = [("GET", "/event-source")]

if options == ["--default-missing"]:
    cases = [("GET", path) for path in (
        "/assets/missing.txt", "/plain/missing.txt", "/assets/virtual",
        "/forward", "/include", "/include-dir", "/assets/present.txt", "/assets/writer.txt",
    )]

if header_octets_probe:
    cases = [("GET", "/headers")]

if response_reset_probe:
    cases = [("GET", f"/reset/{mode}") for mode in ("full", "buffer", "rotated", "new", "rotate-after", "committed")]

if writer_surrogate_probe:
    cases = [("GET", f"/writer-surrogate/{mode}") for mode in (
        "split", "flush", "reset-buffer", "reset", "malformed", "copy-boundary", "end", "close", "latin1",
        "utf16", "buffer-size",
    )]

if session_cookie_order_probe:
    cases = [("GET", f"/session-cookie-order/{mode}") for mode in (
        "sequence", "session-first", "collide", "rotate", "replaced", "committed-rotate", "duplicates", "stale",
    )]

if fixed_length_probe:
    cases = [("GET", f"/fixed-length/{mode}") for mode in (
        "short-stream", "short-writer", "piecewise", "short-empty", "short-flush", "short-close", "exact", "overflow",
        "automatic", "no-content",
    )] + [("HEAD", "/fixed-length/short-stream")]

if date_headers_probe:
    cases = [("GET", ("/date", *fields)) for fields in (
        (),
        ("Sun, 06 Nov 1994 08:49:37 GMT",),
        ("Sunday, 06-Nov-94 08:49:37 GMT",),
        ("Sun Nov  6 08:49:37 1994",),
        ("Sun, 06 Nov 1994 08:49:37 +0530",),
        ("Sun, 06 Nov 1994 08:49:37 GMT-05:30",),
        ("Sun, 06 Nov 1994 08:49:37 UTC",),
        ("Sun, 06 Nov 1994 08:49:37 PST",),
        ("Wed, 29 Jun 1994 08:00:00 PDT",),
        ("Sun, 06 Nov 1994 08:49:37 GMT extra",),
        ("Sun, 32 Nov 1994 26:59:62 GMT",),
        ("Friday, 6 NOVEMBER 1994 8:49:37 gmt",),
        ("Sunday, 06-Nov-94 08:49:37 +0530",),
        ("Sun, 06 Nov 1994 08:49:37 GMT", "invalid"),
        ("Sun, 06 Nov 1994 08:49:37 XYZ",),
        ("Sun, 06 Nov 1994 08:49:37 +2560",),
        ("Sun, 06 Nov 1994 08:49:37",),
        ("bad",),
        ("",),
        ("Sun, 06 Nov 1994 08:49:37 UT",),
        ("Sun, 06 Nov 1994 08:49:37 EST",),
        ("Sat, 01 Jan 0001 00:00:00 GMT",),
    )]

if options == ["--default-redispatch"]:
    cases = [("GET", "/start/" + path) for path in (
        "async-wrapped", "async-missing", "async-present", "async-error-filter", "forward-missing",
        "error-filter", "error-absent", "error-wrapper",
    )]

if options == ["--parameters"]:
    cases = [("POST", "/params/" + variant) for variant in (
        "utf8", "latin", "default", "forward", "async", "forward-original", "forward-supplied", "shared",
        "raw-latin", "raw-utf8", "raw-default", "raw-sjis",
    )]
    cases += [("GET", "/params/scalar" + query) for query in (
        "", "?item=one&item=two&z=last", "?item&z=a=b", "?z=none", "?item=a+b&z=%26",
    )]

if async_timeout_probe:
    cases = [("GET", "/timeout"), ("GET", "/timeout-dispatch")]
if async_access_probe:
    cases = [("GET", "/begin/" + mode) for mode in ("valid", "invalid", "complete", "restart")]
if async_io_handoff_probe:
    cases = [("POST", "/begin/" + mode) for mode in (
        "read-blocking", "read-restart", "write-restart", "complete", "read-eof",
    )]


def observe(port, method, path):
    result = request(port, method, path)
    if not (async_access_probe or async_io_handoff_probe or async_timeout_probe):
        return result
    deadline = time.monotonic() + 3
    while time.monotonic() < deadline:
        trace = request(port, "GET", "/trace")
        if async_timeout_probe and b"complete:" in trace[6]:
            return result[0], result[6], trace[0], trace[6].strip()
        if b"done:" in trace[6]:
            return result[0], result[6], trace[0], trace[6]
        if async_io_handoff_probe and trace[6].rstrip().endswith(b"done;"):
            body = result[6]
            if path.endswith("/write-restart"):
                body = hashlib.sha256(body).digest()
            return result[0], body, trace[0], trace[6]
        time.sleep(0.02)
    raise RuntimeError(f"Async completion was not observed for {path}: {trace}")

if options == ["--library-loader"]:
    # Each request creates new loaders for the same three binary class names.
    cases = [("GET", "/loader")] * 2

if options == ["--mime-types"]:
    # unjw follows the target OpenJDK, supplemented by Web formats.
    static_types = {
        "font.WOFF2": "font/woff2", "data.CSV": "application/x-table",
        "site.wcdemo": "application/x-demo", "image.avif": "image/avif",
        "movie.mp4": "video/mp4", "download.unjwUnknown": None,
        "library.ico": "image/vnd.microsoft.icon", "archive.gz": "application/gzip",
        "app.mjs": "text/javascript", "README.md": "text/markdown",
        "guide.MARKDOWN": "text/markdown", "config.yml": "application/yaml",
        "photo.jxl": "image/jxl",
    }
    cases = [("GET", "/mime")]
    cases += [(method, "/" + name) for method in ("GET", "HEAD") for name in static_types]

if options == ["--libraries"]:
    private_paths = ("/WEB-INF/classes/ServletLibraryProbe.class", "/WEB-INF/lib/direct.jar")
    cases = [("GET", path) for path in (
        "/libraries", "/Direct.txt", "/assets/shared.txt", "/assets/merged/root.txt",
        "/assets/merged/library.txt", "/assets/blocked/child.txt", "/assets/a+b.txt",
        "/assets/a%20b.txt", "/assets/literal%2520.txt", *private_paths,
    )]

distributed = options in (["--distributable"], ["--shared-fragment"],
                          ["--excluded-fragment"], ["--complete-fragment"])
session_probe = distributed or options in (["--local-fragment"], ["--local-session"])
if session_probe:
    cases = [("GET", "/session")] * 2

if pages_probe:
    jsp_cookie_headers = {
        "/cookies.jsp": (),
        "/cookies.jsp?field=name&write=path&v=%2Ftmp": ("id=first",),
        "/cookies.jsp?field=httpOnly&write=maxAge&v=23": ("id=first",),
        "/cookies.jsp?key=id": ("id=first; id=second; flag=",),
        "/cookies.jsp?key=ID": ("ID=upper; id=lower",),
        "/cookies.jsp?key=user-id": ("user-id=a=b; id=1",),
        "/cookies.jsp?key=flag": ("flag=; user-id=two",),
        "/cookies.jsp?key=missing": ("id=one", "id=two; other=3"),
    }
    private_paths = ("/WEB-INF/view.jsp",)
    cases = [("GET", "/hello.jsp" + query) for query in
             ("", "?name=", "?name=A&name=B", "?name=%E6%97%A5%F0%9F%92%BB")]
    cases += [("GET", "/context.jsp"), ("POST", "/context.jsp?q=1&q=2"),
              ("GET", "/context.jsp?q%7Dx=right"),
              ("POST", "/hello.jsp?name=posted"), ("HEAD", "/hello.jsp"),
              ("GET", "/named?name=alias"), ("GET", "/report.jspx?name=xml"),
              ("GET", "/WEB-INF/view.jsp"), ("GET", "/include.jsp?name=include"),
              ("GET", "/send.jsp?view=/hello.jsp&name=forward"),
              ("GET", "/send.jsp?view=/WEB-INF/view.jsp&name=internal"),
              ("GET", "/welcome/?name=welcome"), ("GET", "/name.page?name=custom"),
              ("GET", "/library.jsp?name=jar"), ("OPTIONS", "/hello.jsp")]
    cases += [("GET", "/writer.jsp?text=%E6%97%A5%F0%9F%92%BB"),
              ("GET", "/writerNone.jspx"), ("GET", "/writerGroup.jsp"),
              ("GET", "/writerInclude.jsp")]
    cases += [("GET", "/writerSmall.jsp?text=" + "x" * n) for n in (128, 1023, 1024, 2051)]
    cases += [("GET", "/writerStrict.jsp?text=" + "x" * n) for n in (1, 1023, 1024, 1025)]
    cases += [("GET", "/arguments.jsp" + query) for query in
              ("", "?x=original&x=next&q=one+two%2B%26%3D", "?q=%E6%97%A5",
               "?utf8=1&q=%C3%A9%E6%97%A5", "?utf8=1&q=+a%26b%3Dc%2B%25%E6%97%A5+")]
    cases += [("GET", "/pass.jsp?view=/WEB-INF/arguments.jsp&x=old&q=first"),
              ("GET", "/pass.jsp?view=/WEB-INF/arguments.jsp%3Fx%3Dpath&x=old&q=%26%3D"),
              ("GET", "/pass.jsp?view=/WEB-INF/rawQuery.jsp&q=%C3%A9%E6%97%A5"),
              ("GET", "/arguments.jspx?x=orig&q=xml+value"),
              ("GET", "/pass.jspx?x=orig"),
              ("GET", "/compositePath.jsp?target=arguments&x=one%2Btwo&y=abc"),
              ("GET", "/compositePath.jsp?target=arguments"),
              ("GET", "/compositePath.jspx?target=arguments&x=%26&y=two+words")]
    if options == ["--jsp-jstl-api"]:
        cases += [("GET", "/jstlApi.jsp")]
    if (root / "app/scriptDispatch.jsp").is_file():
        cases += [("GET", path + query) for path in ("/scriptDispatch.jsp", "/scriptDispatch.jspx")
                  for query in ("?q=first", "?q=a%26b%3Dc", "?q=A+B")]
        cases.append(("GET", "/scriptDispatch.jsp?go=yes&q=forward%26next"))
    if (root / "app/beans250.jsp").is_file():
        cases += [("GET", f"/beans{count}.jsp") for count in (250, 251)]
    if (root / "app/scriptTagExpression.jsp").is_file():
        cases += [("GET", path + query) for path in ("/scriptTagExpression.jsp", "/scriptTagExpression.jspx")
                  for query in ("", "?q=", "?q=abc%20xyz")]
    if (root / "app/scriptNamedTag.jsp").is_file():
        cases.append(("GET", "/scriptNamedTag.jsp"))
    if (root / "app/scriptRaw.jsp").is_file():
        cases.append(("GET", "/scriptRaw.jsp?q=unevaluated"))
        cases.append(("GET", "/scriptRaw.jspx?q=expanded&mode=direct"))
    if (root / "app/scriptTagFile.jsp").is_file():
        cases += [("GET", "/scriptTagFile.jsp" + query) for query in ("", "?q=", "?q=abc%20xyz")]
    if (root / "app/scriptNamedBody.jsp").is_file():
        cases += [("GET", "/scriptNamedBody.jsp" + query) for query in ("", "?q=", "?q=abc%20xyz")]
        cases.append(("GET", "/scriptNamedBody.jspx"))
    if (root / "app/scriptElement.jsp").is_file():
        cases += [("GET", path + query) for path in ("/scriptElement.jsp", "/scriptElement.jspx")
                  for query in ("", "?q=", "?q=a%26b%3Dc", "?q=%22%3C%3E")]
    if (root / "app/scriptSetter.jsp").is_file():
        cases += [("GET", path + query) for path in ("/scriptSetter.jsp", "/scriptSetter.jspx")
                  for query in ("", "?q=", "?q=a%26b%3Dc")]
    if (root / "app/dispatch246.jsp").is_file():
        cases += [("GET", f"/dispatch{count}.jsp?q=a%26b%3Dc") for count in (246, 247, 248, 300)]
    if (root / "app/getters.jsp").is_file():
        cases.append(("GET", "/getters.jsp"))
        cases.append(("GET", "/loopGetters.jsp"))
        cases.append(("GET", "/requestGetters.jsp"))
        cases += [("GET", "/contextGetters.jsp?config=sessionCookieConfig&key=" + key)
                  for key in ("name", "httpOnly", "maxAge", "secure", "path", "domain")]
        cases += [("GET", "/dynamicBeanGetters.jsp?prop=label&dynamic=description&side=side&loc=location&field=" + key + "&alt=" + alt)
                  for key in ("rank", "active", "name") for alt in ("yes", "no")]
        cases += [("GET", "/dynamicBeanGettersForward?key=text&local=localText&direct=directText&branch=branchValue&marker=marker&origin=origin&way=way&source=source&route=route&named=name&caught=reason&passed=message&alt=" + alt)
                  for alt in ("yes", "no")]
        cases += [("GET", "/dynamicBeanGettersForward?field=custom&other=fixed&method=method&slot=" + slot)
                  for slot in ("selected", "different")]
        cases += [("GET", "/dynamicBeanGettersChain.jsp?first=holder&second=item&last=description"
                          "&store=stored&key=label&conn=servletConnection&prop=secure&other=" + query)
                  for query in ("description&alt=yes", "side&alt=no")]
        cases += [("GET", "/dynamicBeanGettersAlias.jsp?dynamic=description&requestName=method&alt=" + alt)
                  for alt in ("yes", "no")]
        cases += [("GET", "/dynamicServletGetters.jsp?" + query) for query in (
            "req=method&res=status&conn=secure&app=majorVersion&position=1",
            "req=contentLengthLong&res=committed&conn=protocol&app=contextPath&position=0",
            "req=requestURI&res=characterEncoding&conn=secure&app=minorVersion&position=1")]
    if (root / "app/deferredResolver.jsp").is_file():
        cases += [("GET", "/deferredResolver.jsp?q=one&q=two"), ("GET", "/deferredInput.jsp")]
    if (root / "app/pageEl.jsp").is_file():
        cases += [("GET", "/pageEl.jsp?el=1"), ("GET", "/factory"), ("GET", "/factory?session=yes")]
    if options in (["--jsp-script"], ["--jsp-tags"]):
        cases += [("GET", "/pageBeanLocal.jsp")]
        cases += [("GET", "/iteration.jsp" + query) for query in
                  ("", "?x=", "?x=one,,two;three;", "?x=%3C%26&x=2&x=3&x=4&x=5&x=6", "?x=%F0%9F%92%BB")]
        cases += [("GET", "/deferredLoop.jsp" + query) for query in
                  ("", "?q=a,b&q=second", "?q=%E6%97%A5&q=2")]
        cases += [("GET", "/deferredScript.jsp?q=aa,bb&q=cc")]
        cases += [("GET", "/deferredLiteral.jsp?q=page"), ("GET", "/deferredGroup.jsp?q=group")]
        cases += [("GET", "/scriptRange.jsp?end=" + end) for end in ("0", "1", "6")]
        cases += [("GET", "/scriptItems.jsp" + query) for query in ("", "?words=a,b%3Bc&word=one&word=two", "?consume=1")]
        cases += [("GET", "/scriptDynamic.jspx" + query) for query in ("", "?q=abc")]
        cases.append(("GET", "/scriptNamedNamespace.jspx"))
        cases.append(("GET", "/scriptXml.jsp"))
        cases.append(("GET", "/scriptReader.jsp"))
        cases.append(("GET", "/scriptUrlContext.jsp"))
        cases += [("GET", "/scriptCatch.jsp" + query) for query in ("", "?mode=throw", "?mode=inner")]
        cases += [("GET", "/scriptCapture.jsp" + query) for query in
                  ("", "?q=", "?q=%3Ca%26%3E", "?raw=1", "?raw=1&q=%3Ca%26%3E")]
        cases += [("GET", "/scriptClassic.jsp?mode=" + mode) for mode in
                  ("direct", "empty", "buffer", "error", "throw", "stop")]
        cases += [("GET", "/scriptBean.jsp" + query) for query in ("", "?existing=1", "?remove=1")]
        cases += [("GET", page + query) for page in ("/scriptChoice.jsp", "/scriptChoice.jspx")
                  for query in ("", "?q=first", "?q=skip", "?q=other")]
        cases += [("GET", "/urls.jsp" + query) for query in
                  ("", "?q=", "?q=one+two&q=A%2BB&name=%26", "?q=%3C%26%22%2F%25",
                   "?q=!~*%27%28%29-_.", "?q=%E6%97%A5%F0%9F%92%BB", "?go=true&q=A+B")]
        cases += [("GET", "/scriptTransfer.jsp" + query) for query in
                  ("", "?action=direct", "?action=forward&q=a%26b", "?action=redirect&q=A+B")]
        cases += [("GET", page + query) for page in ("/scriptActions.jsp", "/scriptActions.jspx")
                  for query in ("", "?q=first", "?q=%3C%26%3E")]
    if options == ["--jsp-tags"]:
        cases += [("GET", "/discardTransfer.jsp?from=" + tag)
                  for tag in ("none", "url", "message", "number", "parse", "nested")]
        cases += [("GET", "/" + page + query) for page in ("pageFunctions.jsp", "pageFunctions.jspx", "pageTag.jsp", "pageTag.jspx")
                  for query in ("", "?q=", "?q=++text++", "?q=%E6%97%A5%F0%9F%92%BB")]
        cases += [("GET", "/composite.jsp" + query) for query in
                  ("", "?x=&y=", "?x=A&x=B&y=C&x%7Dy=brace", "?x=%3Ca%3E%26&y=two+words",
                   "?x=%E6%97%A5&y=%F0%9F%92%BB", "?x=%22%27%26%3C%3E&escape=TrUe&tail=ue",
                   "?escape=false&y=%3Ctag%3E")]
        cases += [("GET", "/" + page + query) for page in ("tags.jspx", "legacyTags.jspx", "markup.jspx", "document.jspx", "element.jsp", "element.jspx", "namedDispatch.jsp", "namedDispatch.jspx")
                  for query in ("", "?q=", "?q=+aBc+&q=two&extra=%26", "?q=%3Cx%3E%26",
                                "?q=%22%26%3E&raw=1", "?q=%E6%97%A5%F0%9F%92%BB")]
        cases += [("POST", "/requestEncoding.jsp?" + mode) for mode in
                  ("default", "saved", "existing", "override", "explicit", "invalid")]
        cases += [("POST", "/requestEncoding.jspx?" + mode) for mode in ("default", "existing")]
        cases += [("GET", "/" + page + query) for page in ("setTimeZone.jsp", "setTimeZone.jspx")
                  for query in ("", "?zone=", "?zone=++", "?zone=unknown", "?zone=Asia/Tokyo",
                                "?zone=America/New_York", "?zone=GMT%2B0530", "?zone=UTC")]
        cases += [("GET", "/objects?date=" + lang + "&pattern=yyyy-MM-dd+HH%3Amm+Z" + query)
                  for lang in ("en-US", "ja-JP", "")
                  for query in ("", "&zone=GMT%2B0200", "&zone=", "&xml=1")]
        cases += [("GET", "/parseDate.jsp?lang=" + lang + "&kind=" + kind + "&style=" + style + query)
                  for lang in ("en-US", "ja_JP")
                  for kind, style, query in (("date", "medium", ""), ("TIME", "bad", "&input="),
                                             ("both", "short", "&input=2024-02-29"),
                                             ("invalid", "long", "&input=2023-02-29"),
                                             ("date", "SHORT", "&input=1970-01-01tail"),
                                             ("both", "bad", "&input=bad"))]
        cases.append(("GET", "/parseDate.jspx"))
        cases += [("GET", "/numbers.jsp?lang=" + lang + query)
                  for lang in ("en-US", "de_DE", "ja_JP")
                  for query in ("&kind=number", "&kind=currency&input=123.45",
                                "&kind=PERCENT&input=1%2C25", "&kind=bad&input=bad")]
        cases.append(("GET", "/numbers.jspx"))
        cases += [("GET", "/messages.jsp?lang=" + lang + "&name=Ada" + query)
                  for lang in ("fr_FR", "en_US")
                  for query in ("&other=Bob&key=app.title", "&key=unknown", "")]
        cases.append(("GET", "/messages.jspx"))
        cases += [("GET", "/bundleLocale.jsp?languages=" + languages + "&key=app.title" + query)
                  for languages, query in (("de-DE,fr-CA", ""), ("fr-FR", ""), ("en-US", ""),
                                           ("en-US", "&fallback=fr_CH"), ("", ""), ("", "&fallback=fr"))]
        cases += [("GET", "/formatLocale.jsp?languages=" + languages + query)
                  for languages, query in (("zz-ZZ,de-DE", ""), ("zz-ZZ", "&fallback=fr_FR"),
                                           ("de-DE", "&lang=zz_ZZ&fallback=en_US"),
                                           ("fr-FR", "&lang=de_ZZ"), ("", ""), ("", "&fallback=de_DE"))]
        cases.append(("GET", "/flushParams.jsp"))
        cases += [("GET", "/pass.jsp?view=/WEB-INF/decode.jsp&q=" + value)
                  for value in ("ascii", "%C3%A9%E6%97%A5")]
        cases += [("GET", path) for path in jsp_cookie_headers]
        cases += [("GET", "/urlLatin.jsp?q=%C3%A9%E6%97%A5"), ("GET", "/urlSession.jsp")]
        cases += [("GET", "/catching.jsp" + query) for query in ("", "?start=0", "?start=2", "?start=invalid")]
        cases += [("GET", "/dynamicScope.jsp" + query) for query in (
            "", "?key=Aa&x=a&x=b", "?key=BB", "?key=unknown", "?key=%E5%90%8D%E5%89%8D", "?key=",
        )]
        cases += [("GET", "/pageFragmentError.jsp?fragment=" + mode) for mode in ("null", "writer")]
        cases += [("GET", "/pageFileFragments.jsp" + q) for q in ("", "?skip=true")]
        cases += [("GET", "/pageBeanAll.jsp" + q) for q in ("", "?count=7&label=A&label=B&junk=x", "?label=A&count=6&items=first&items=last", "?label=&count=")]
        cases += [("GET", "/" + page + q) for page in ("pageBeanNamed.jsp", "pageBeanNamed.jspx")
                  for q in ("", "?q=", "?q=x%26y&label=unused&count=7", "?q=%E6%97%A5%F0%9F%92%BB")]
        cases += [("GET", "/pageBeanDynamic.jsp?extra=summary&history=order&bad=absent&pos=1&" + q)
                  for q in ("key=count&v=13&next=7", "key=label&v=red&next=green")]
        cases += [("GET", "/pageBean.jspx?q=xml")]
        cases += [("GET", "/pageBean.jsp" + q) for q in ("", "?n=8&label=foo&q=A", "?n=&label=&q=B")]
        cases += [("GET", "/pageJava.jsp?q=A"), ("GET", "/pageJava.jsp?q=C"), ("GET", "/pageJava.jspx?q=B")]
        cases += [("GET", "/pageFileVars.jsp"), ("GET", "/pageFileVarError.jsp")]
        cases += [("GET", "/pageFileExtra.jsp?q=A")]
        cases += [("GET", "/pageFileJar.jsp?q=fromJar")]
        cases += [("GET", "/pageFile.jsp" + q) for q in ("?q=title&count=2", "", "x?q=tag")]
        cases += [("GET", "/pageTypes.jsp" + q) for q in (
            "", "?b=-128&s=32767&ch=xyz&f=2.75&n=35&d=1.2300&item=x&item=y&mode=HALF_UP",
            "?b=&s=&ch=&f=&n=&d=&item=&mode=")]
        cases += [("GET", "/pageArchive.jsp?q=docs&n=4294967297&f=1.25"), ("GET", "/pageArchive.jsp")]
        cases += [("GET", "/pageNamed.jsp" + q) for q in ("?q=a%26b", "?skip=true", "x?q=xml")]
        cases += [("GET", "/pageClassic.jsp?mode=" + mode) for mode in ("repeat", "direct", "empty", "stop", "error")]
        cases += [("GET", "/pageDynamic.jsp" + q) for q in ("?q=abc", "?skip=true", "?stop=true", "x?q=xyz")]
        cases += [("GET", "/pageDynamicCapture.jsp?q=ok")]
        cases += [("GET", "/pageRepeat.jsp?dispatch=" + arg) for arg in ("default", "false", "true", "forward")]
        cases += [("GET", "/pageRepeat.jsp" + q) for q in ("", "?writers=1", "?writers=more", "?stop=true", "?stop=false")]
        cases += [("GET", "/objects?contextApi=1"), ("GET", "/capture.jsp?go=true")]
        cases += [("GET", "/objects?pageApi=" + value) for value in ("", "a", "%E6%97%A5")]
        cases += [("GET", "/closures.jsp" + query) for query in (
            "", "?x=", "?x=first", "?x=%E6%97%A5",
        )]
        cases += [("GET", "/lambdas.jsp" + query) for query in (
            "", "?x=", "?x=%20abc%20", "?x=%E6%97%A5",
        )]
        cases += [("GET", "/assignment.jsp" + query) for query in (
            "", "?x=a&y=b", "?x=%E6%97%A5&y=", "?x=&y=yes",
        )]
        cases += [("GET", "/collections.jsp" + query) for query in (
            "", "?x=a&y=a&key=a&i=0", "?x=%20abc%20&y=b&key=b&i=1",
            "?x=%3C%26&key=x&i=2", "?x=%E6%97%A5&y=yes&key=y&i=3", "?key=other&i=9",
        )]
        cases += [("GET", "/arithmetic.jsp" + query) for query in (
            "", "?x=12&a-b=value", "?x=-3", "?x=2.5", "?x=2e2", "?x=", "?x=bad",
        )]
        cases += [("GET", "/comparisons.jsp" + query) for query in (
            "", "?x=2&flag=TRUE", "?x=010&flag=no", "?x=11&flag=false", "?x=", "?x=bad&start=bad",
        )]
        cases += [("GET", "/logical.jsp" + query) for query in (
            "", "?start=bad", "?flag=false&x=a&start=bad", "?flag=true&start=bad",
            "?flag=TRUE&x=skip&start=0", "?flag=true&x=one&x=two&start=1", "?x=skip",
        )]
        cases += [("GET", "/xmlTags.jsp?id=" + quote(key, safe="") + "&xml=" + quote(xml, safe=""))
                  for key, xml in (("one", "<r>ok</r>"), ("two", "<r/>"), ("absent", "<r>"),
                                   ("' or true() or '", "<r>&amp;</r>"))]
        cases.append(("GET", "/xmlTags.jspx"))
        cases.append(("GET", "/xmlTransform.jspx"))
        cases += [("GET", "/xmlTransform.jsp?id=" + quote(key, safe=""))
                  for key in ("", "a", "b", "absent", "' or true() or '")]
        cases += [("GET", "/imports.jsp" + query) for query in (
            "", "?path=/importTarget.jsp&value=local&extra=true&encoding=UTF-8",
            "?path=importSample.txt&value=%3Cx%3E&encoding=ISO-8859-1",
            "?path=/not-found.txt&value=a+b&encoding=UTF-8")]
        import_port = import_fixture()
        cases += [("GET", f"/importRemote.jsp?port={import_port}&mode=" + mode)
                  for mode in ("utf8", "long", "latin", "override&encoding=UTF-8", "missing")]
        cases.append(("GET", "/objects?sql=query&id=0"))
        cases.append(("GET", "/objects?sql=transaction&level=repeatable_read"))
        cases.append(("GET", "/objects?sql=source&user=user%2B1"))
        cases.append(("GET", "/objects?sql=invalidContext"))
        cases.append(("GET", "/objects?filterXml=1"))
        cases += [("GET", "/objects?sql=1" + suffix) for suffix in ("", "&value=O%27Brien%3F")]
        cases += [("GET", "/objects?field=" + field) for field in
                  ("current", "index", "count", "first", "last", "begin", "end", "step")]
        cases += [("GET", "/capture.jsp" + query) for query in
                  ("", "?x=", "?x=%3Ca%3E%26", "?y=+%26%3C+", "?x=%F0%9F%92%BB", "?x=++")]
        cases += [("GET", "/scopes.jsp" + query) for query in
                  ("", "?x=", "?x=%3Ca%3E&x=second", "?x=%E6%97%A5")]
        cases += [("GET", "/conditions.jsp" + query) for query in
                  ("", "?x=", "?x=abc", "?x=another", "?x=b", "?x=x%3D%3Dy",
                   "?x=%3Ca%3E", "?forward=TrUe&name=sent", "?forward=false&x=+abc+")]
        cases += [("GET", "/objects" + query) for query in
                  ("", "?fill=1&x=a&x=&x=b", "?x=", "?fill=1&i=0&k=data&x=one&x=two",
                   "?fill=1&i=1&k=1&x=first&x=second", "?fill=1&i=-1", "?fill=1&i=8",
                   "?fill=1&i=bad", "?fill=1&i=&k=missing")]
        cases += [("GET", "/functions.jsp" + query) for query in
                  ("", "?x=", "?x=abc,,DeF;b&start=2", "?x=+AbC%3C%26+&a%2Cb=right",
                   "?x=,;;,", "?x=a%F0%9F%92%BBb&start=3",
                   "?x=%26%3C%3E%27%22%F0%9F%92%BB%26amp%3B%26%26")]
        cases += [("GET", page + query) for page in ("/tags.jsp", "/current.jsp") for query in
                  ("", "?x=", "?x=%26%3C%3E%27%22", "?x=%E6%97%A5%F0%9F%92%BB%26amp%3B")]
    if options == ["--jsp-pages"]:
        cases += [("GET", "/failure.jsp"), ("GET", "/failed.jsp?i=3"),
                  ("GET", "/failed.jsp?i=0"), ("POST", "/failed.jsp?i=x"),
                  ("GET", "/failed.jspx?i=0"), ("GET", "/ordinaryTarget.jsp")]
        cases += [("GET", "/go?name=forward"), ("GET", "/embed?name=include")]

if jsp_file_probe:
    cases = [("GET", path) for path in ("/page", "/second", "/original")]

if options == ["--jsp-descriptor"]:
    cases = [("GET", "/descriptors")] * 2

if options == ["--context-lookup"]:
    cases = [("GET", "/context/first"), ("GET", "/context/second")]

if options == ["--reflection-adapters"]:
    cases = [("GET", "/adapters")] * 2

if options == ["--request-identity"]:
    cases = [("GET", "/remember")]

if options == ["--http-methods"]:
    cases = [(verb, "/endpoint") for verb in
             ("GET", "HEAD", "PATCH", "POST", "PUT", "DELETE", "OPTIONS", "PROPFIND")]
    cases.extend([("OPTIONS", "/options"), ("HEAD", "/head-only"), ("POST", "/endpoint?rewrite")])

if options == ["--filter-bases"]:
    cases = [("GET", "/filters/run"), ("POST", "/filters/run"),
             ("GET", "/filters/stop"), ("GET", "/filters/invalid")]

upload_probe = options in (["--uploads"], ["--legacy-uploads"])
if upload_probe:
    cases = [(method, path) for path in ("/disk", "/memory", "/relative", "/absolute", "/external", "/retry")
             for method in ("POST", "GET")]
    cases.extend([("POST", "/delete"), ("POST", "/missing")])
tempdir_probe = options in (["--tempdir"], ["--legacy-tempdir"])
if tempdir_probe:
    cases = [("GET", "/write"), ("GET", "/read")]
if options in (["--ordered"], ["--legacy-ordered"]):
    cases = [("GET", "/ordered")]
if options == ["--legacy-api"]:
    cases = [("GET", "/legacy")]
if options == ["--servlet-api"]:
    cases = [("GET", "/api")]
if availability_probe:
    cases = [("GET", path) for path in (
        "/info", "/startup", "/lazy", "/lazy", "/permanent", "/permanent",
        "/retry", "/retry", "/temporary", "/temporary", "/info", "/temporary/resume",
        "/retry", "/info",
    )]

if dynamic_availability:
    cases.insert(9, ("GET", "/other"))
    cases[6:6] = [("GET", "/supplied")] * 2
reference_options = ["--listeners"] if dynamic_availability else []
runtime_options = ["--allow-dir", root / "external"] if upload_probe else []
locale_properties = []
if locale_limit is not None:
    reference_options = ["--max-accept-languages", str(locale_limit)]
    runtime_options.extend(reference_options)
if standard_locales:
    locale_properties = ["-Dorg.apache.tomcat.util.http.parser.StandardAcceptLanguageParser=true"]
    runtime_options.extend(locale_properties)
if pages_probe and (language := os.environ.get("UNJW_JSP_LANGUAGE")):
    locale_properties.append("-Duser.language=" + language)
    runtime_options.append("-Duser.language=" + language)
if lifecycle_probe:
    reference_options = ["--lifecycle"]
    cases = [("GET", path) for path in ("/report", "/work", "/report", "/work", "/report")]
if roles_probe or security_probe:
    reference_options = ["--declare-roles"]
    users = []
    for role in ("reader", "writer", "after", "base", "**", "annotated", "listener"):
        salt = os.urandom(16)
        digest = hashlib.pbkdf2_hmac("sha256", b"fixture", salt, 10000)
        users.append(dict(name="stars" if role == "**" else role, roles=[role],
                          iterations=10000, salt=salt.hex(), hash=digest.hex()))
    realm = root / "realm.json"
    realm.write_text(json.dumps({"users": users}))
    runtime_options = ["--realm", realm]
    cases = [("GET", (path, user["name"])) for path in
             ("/roles/all", "/roles/any", "/roles/static", "/roles/method") for user in users]
    cases.append(("GET", ("/roles/all", None)))

if security_probe:
    runtime_options += ["--https-redirect-origin", "https://127.0.0.1"]
    cases = [(method, (path, user)) for path in ("/rules", "/alias")
             for method, user in (("GET", None), ("POST", None), ("POST", "reader"),
                                  ("POST", "writer"), ("PUT", None), ("DELETE", None),
                                  ("PATCH", None), ("PATCH", "reader"), ("PATCH", "stars"))]
    cases.extend([("GET", ("/fixed", None)), ("GET", ("/locked", None))])

if listener_probe:
    reference_options = ["--listeners"]
    cases = [("GET", "/events")] * 2

if listener_context_probe:
    reference_options = ["--listeners"]
    cases = [("GET", "/listener-context")]

if context_listener_failure_probe:
    reference_options = ["--listener-failure"]
    cases = [("GET", "/probe")]

if request_listener_failure_probe:
    cases = [("GET", path) for path in ("/init", "/snapshot", "/destroy", "/snapshot",
                                        "/flushed", "/snapshot", "/async", "/snapshot")]

if request_attribute_failure_probe:
    paths = ["/handled", "/snapshot", "/buffered", "/snapshot", "/flushed", "/snapshot"]
    if options == ["--request-attribute-failure"]:
        paths += ["/async", "/snapshot"]
    paths += ["/async-recover", "/snapshot", "/async-completing", "/snapshot"]
    cases = [("GET", path) for path in paths]

if scope_attribute_failure_probe:
    cases = [("GET", "/context"), ("GET", "/session")]

if session_binding_failure_probe:
    cases = [("GET", path) for path in ("/replacement", "/remove", "/clear", "/invalidate", "/listeners")]

if filter_probe:
    reference_options = ["--listeners"]
    cases = [("GET", "/filtered/one"), ("GET", "/filtered/two"), ("GET", "/other")]

if servlet_probe:
    reference_options = ["--listeners"]
    cases = [("GET", path) for path in ("/fixed", "/eager/test", "/supplied", "/lazy",
                                        "/fixed", "/sample.txt")]
    cases.append(("POST", "/eager/test"))

if mounted:
    mount = "/shop" if options == ["--context-path"] else "/team/東京 shop"
    prefix = quote(mount)
    escaped = prefix.replace("shop", "%73hop")
    reference_options = runtime_options = ["--context-path", mount]
    cases = [("GET", prefix + suffix) for suffix in (
        "/api/start?x=1", "/api/forward", "/api/include", "/api/async",
        "/api/session", "/api/redirect", "/example.txt", "?x=1", "/api/resume?y=2", "/api/fail",
    )]
    cases += [("GET", path) for path in (
        "/api/start", prefix + "per/api/start", prefix + "/WEB-INF/web.xml", prefix + "/../api/start",
        prefix + ";jsessionid=abc?z=1", prefix + ";v=123/api/start", prefix + ";v=123/api/forward",
        prefix + ";v=123/api/resume", escaped + "/api/start", escaped + "/api/forward",
    )]
    relative_paths = (
        "/api/%73ub/relative", "/api/sub;v=1/relative", "/api/a//b/relative",
        "/api/%E6%9D%B1%20%23%25%3F/relative", "/api/a+b!$&'()*,:=@~/relative",
        "/api/dir/outer",
    )
    cases += [("GET", prefix + path) for path in relative_paths]

if context_listener_failure_probe and len(options) > 1 and options[1] != "shutdown":
    phase = options[1]
    commands = [
        ("Tomcat", ["java", "-Djava.awt.headless=true", "-cp", classpath,
                    "ServletReferenceServer", root / "tomcat", root / "app.war", *reference_options]),
        *((artifact, [cli, "run", "--listen", "127.0.0.1:0", root / artifact])
          for artifact in ("app.wasm", "app.component.wasm")),
    ]
    if phase == "construct":
        required = [b"construct broken", b"construct also-broken", b"construct last"]
        messages = (b"probe-construct-broken", b"probe-construct-also-broken")
    else:
        required = context_failure_start + context_failure_stop
        messages = (b"probe-initialize-first", b"probe-initialize-dynamic", b"probe-destroy-first", b"probe-destroy-dynamic")
    for name, command in commands:
        result = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=45)
        output = result.stdout
        if (result.returncode == 0 or b"Serving HTTP on " in output
                or context_failure_events(output) != required
                or any(message not in output for message in messages)):
            raise RuntimeError(f"{name} did not reject {phase} with the expected events and diagnostics: {output[-5000:]}")
        print(f"PASS {name} ({phase} startup rejected)")
    sys.exit(0)

# Keep the three baseline requests used to validate the reference page.
if pages_probe and (pattern := os.environ.get("UNJW_JSP_CASES")):
    selected = [case for case in cases[3:] if re.search(pattern, case[1])]
    if not selected:
        raise RuntimeError(f"No JSP cases match {pattern!r}")
    cases = cases[:3] + selected

if pages_probe:
    jsp_hooks = sum(path.startswith("/pageJava.jsp?") for _, path, *_ in cases)
if jsp_hooks:
    reference_options.append("--jsp-hooks")

reference = server(["java", "-Djava.awt.headless=true", *locale_properties, "-cp", classpath,
                    "ServletReferenceServer", root / "tomcat", root / "app.war", *reference_options])
with (contextlib.nullcontext() if options == ["--mime-types"] else reference) as port:
    if options == ["--mime-types"]:
        expected = [(200, "text/plain;charset=ISO-8859-1",
                     b"code.java=text/plain\napp.mjs=text/javascript\na.tar.GZ=application/gzip\n"
                     b"no-extension=null\nfile.=null\na.jpg/file=null\n.woff2=font/woff2\n"
                     b"test.WcDemo=application/x-demo\nunknown.unjwUnknown=null\n"
                     b"logo.AVIF=image/avif\ndata.CsV=application/x-table\n")]
        for method, path in cases[1:]:
            body = b"library\n" if path == "/library.ico" else b"content\n"
            expected.append((200, static_types[path[1:]], body if method == "GET" else b""))
    else:
        expected = [observe(port, *case) for case in cases]
    if pages_probe:
        for case, result in zip(cases, expected):
            path = case[1]
            if not path.startswith("/dynamicBeanGetters"):
                continue
            alternate = path.endswith("&alt=yes")
            choice = b"first:fresh" if alternate else b"second:stored"
            required = [b"choice=" + choice, b"built=right" if alternate else b"built=left",
                        b"fields=inherited:shadow:global"]
            if path.startswith("/dynamicBeanGettersForward?"):
                name = b"alternate" if alternate else b"request"
                required = [b"scopes=" + name + b":" + name + b":session:application", b"change=updated",
                            b"local=local:direct" if alternate else b"local=factory:direct",
                            b"sources=constructor:helper",
                            b"passed=first:second",
                            b"relay=alpha:delta:nested-yes" if alternate else b"relay=beta:gamma:nested-no",
                            b"typed=pickup" if alternate else b"typed=shipment",
                            b"factory=" + (b"inherited" if alternate else b"overridden") + b":default:virtual:changed",
                            b"branch=yes7:long10" if alternate else b"branch=other4:short10",
                            b"named=yes::caught:argument" if alternate else b"named=:no:caught:argument"]
            if path.startswith("/dynamicBeanGettersForward?field="):
                fixed = b"external" if path.endswith("=selected") else b""
                required = [b"read=external:1:" + fixed + b":internal", b"write=after", b"alias=GET"]
            if path.startswith("/dynamicBeanGettersChain.jsp?"):
                required = [b"chain=fresh:3" if alternate else b"chain=stored:3", b"write=changed",
                            b"condition=first" if alternate else b"condition=left", b"connection=false"]
            if path.startswith("/dynamicBeanGettersAlias.jsp?"):
                required = [b"alias=" + choice, b"assignment=" + choice,
                            b"selection=first" if alternate else b"selection=stored",
                            b"servlet=GET"]
            if result[0] != 200 or any(line not in result[2].splitlines() for line in required):
                raise RuntimeError(f"unexpected reference bean properties for {path}: {result}")
    if context_listener_failure_probe and expected != [(200, b"available")]:
        raise RuntimeError(f"Tomcat context listener shutdown fixture failed: {expected}")
    if date_headers_probe:
        if (any(status != 200 for status, _ in expected)
                or expected[0][1] != b"-1\n"
                or expected[4][1] != b"784091977000\n"
                or expected[14][1] != b"IllegalArgumentException: Sun, 06 Nov 1994 08:49:37 XYZ\n"):
            raise RuntimeError(f"Tomcat date header probe failed: {expected}")
    if response_reset_probe:
        committed_cookies = ["JSESSIONID", "application"]
        fields = [(status, cookies) for status, cookies, _ in expected]
        if (fields != [(200, []), (201, committed_cookies), (200, []),
                       (200, ["JSESSIONID"]), (200, ["JSESSIONID"]), (201, committed_cookies)]
                or any(b"sameSession=true" not in body for _, _, body in expected)):
            raise RuntimeError(f"Tomcat response reset probe failed: {expected}")
    if writer_surrogate_probe:
        bodies = [b"[\xf0\x9f\x98\x83]", b"[a\xf0\x9f\x98\x83b]", b"?]", b"?]",
                  b"[?a??\xf0\x9f\x98\x83]", b"[" + b"x" * 8191 + b"\xf0\x9f\x98\x83]", b"[a", b"[a", b"[?]",
                  b"\xfe\xff\x00[\xd8=\xde\x03\x00]", b"resize rejected=true"]
        if expected != [(200, body) for body in bodies]:
            raise RuntimeError(f"Tomcat writer surrogate probe failed: {expected}")
    if session_cookie_order_probe:
        generated = "JSESSIONID=current; Path=/; HttpOnly"
        wire = [["pref=before", generated, "theme=after"], [generated, "pref=after"],
                [generated, "pref=between", "JSESSIONID=wrong-two", "Jsessionid=case-different",
                 "JSESSIONID-shadow=prefix-different"], [generated, "pref=between", generated],
                ["custom=only", generated], [generated, "pref=after"]]
        if ([(status, cookies) for status, cookies, _ in expected[:6]] != [(200, cookies) for cookies in wire]
                or not expected[5][2].endswith(b"rotated=true")
                or expected[6:] != [(200, [], b"live:true:true"), (200, [], b"last:false:true")]):
            raise RuntimeError(f"Tomcat session cookie order probe failed: {expected}")
    if fixed_length_probe:
        results = [(200, "7", b"part", False), (200, "7", b"\xc3\xa9\xe2\x82\xac", False),
                   (200, "7", b"ab\xc3\xa9cde", True),
                   (200, "7", b"", False), (200, "7", b"part", False), (200, "7", b"part", False),
                   (200, "7", b"1234567", True), (200, "7", b"1234567", True), (200, "7", b"1234567", True),
                   (204, None, b"", True), (200, "7", b"", True)]
        if expected != results:
            raise RuntimeError(f"Tomcat fixed-length probe failed: {expected}")
    if header_octets_probe:
        status, fields, body = expected[0]
        wire = ((b"caf\xe9", b"\x80\xff"), (b"before", b"after\xb5"), (),
                (b"\xf1",), (b"one\ttwo",), (b"value=\xe9",))
        if (status != 200 or fields != wire or b"X-Outside listed true" not in body
                or b"X-Outside listed false" not in body):
            raise RuntimeError(f"Tomcat header octets probe failed: {expected}")
    if event_source_probe:
        body = (b"true true true\n" + b"true true name\n" * 3
                + b"true true true true\ntrue true true\nnull source true\n")
        if expected != [(200, body)]:
            raise AssertionError(expected)
    if default_mapping_probe:
        mapped = b"[/mapping/*,child,mapping,PATH]\n"
        if expected != [(200, mapped * 2 + b"true\n[,,,null]\n[,,,null]\ntrue\n")]:
            raise AssertionError(expected)
    if options == ["--default-missing"]:
        missing = b"The requested resource [/assets/missing.txt] is not available"
        results = [
            (410, "REQUEST", b"410 " + missing),
            (404, "REQUEST", b"/plain/missing.txt default"),
            (200, None, b"filter provided a resource"),
            (410, "FORWARD", b"410 " + missing),
            (200, None, b"start " + missing + b" /assets/missing.txt REQUEST"),
            (200, None, b"start /assets/ REQUEST"),
            (200, "REQUEST", b"present"),
            (200, "REQUEST", b"x" * 8191 + "😀日本語".encode() + b"y" * 8192),
        ]
        if expected != results:
            raise AssertionError((results, expected))
    if options == ["--default-redispatch"]:
        missing = b"The requested resource [/target/missing] is not available"
        results = [
            (410, "ASYNC default true /target/wrapped?stage=next", None,
             b"404 The requested resource [/target/wrapped] is not available"),
            (404, "ASYNC default true /target/missing?stage=next", None,
             b"404 /start/async-missing?x=42 driver " + missing),
            (200, "ASYNC default true /target/present.txt?x=42", None, b"present"),
            (409, None, "ERROR /report/render default",
             b"409 /start/async-error-filter?x=42 driver requested error"),
            (404, None, None, b"404 /start/forward-missing?x=42 driver " + missing),
            (409, None, "ERROR /report/render default",
             b"409 /start/error-filter?x=42 driver requested error"),
            (403, None, "ERROR /report/absent default", b""),
            (412, None, "ERROR /report/wrapper default", b"wrapped error 412"),
        ]
        if expected != results:
            raise AssertionError((results, expected))
    if async_timeout_probe:
        markers = [
            (200, b"timed out", 200, b"timeout:true;complete:/timeout:true:true;"),
            (200, b"recovered", 200, b"timeout:true;ASYNC;complete:/timeout-dispatch:true:true;"),
        ]
        if expected != markers:
            raise AssertionError((expected, markers))
    if async_access_probe:
        markers = (
            b"dispatch-return:closed:closed:false;done:closed:closed:true:true;",
            b"invalid:live:live;dispatch-return:closed:closed:false;done:closed:closed:true:true;",
            b"complete-return:live:live;done:live:live:true:true;",
            b"dispatch-return:closed:closed:false;start:live:live;restart:true:live:live;done:live:live:true:true;",
        )
        for expected_state, (status, _, trace_status, trace) in zip(markers, expected):
            if (status, trace_status) != (200, 200) or expected_state not in trace:
                raise RuntimeError(f"Tomcat async ownership probe failed: {expected}")
    if async_io_handoff_probe:
        output = hashlib.sha256(b"o" * (64 * 1024 - 1) + b"|new").digest()
        results = (
            (b"bc", b"first-read:97;target-blocking:true;done;"),
            (b"bc", b"first-read:97;restart;second-read:bc;done;"),
            (output, b"first-write;restart;buffer-advanced:true;second-write;done;"),
            (b"ooo|", b"first-write;done;"),
            (b"empty", b"first-end;restart;already-finished:true;timeout;done;"),
        )
        for (body, expected_trace), (status, actual_body, trace_status, trace) in zip(results, expected):
            if (status, actual_body, trace_status, trace.strip()) != (200, body, 200, expected_trace):
                raise RuntimeError(f"Tomcat async I/O handoff probe failed: {expected}")
    if pages_probe:
        for case, item in zip(cases, expected):
            if case[1].startswith("/deferredResolver.jsp?") and item[2].strip() != (
                    b"custom=[first:first][second:intercepted]\nimplicit=[one][two]"):
                raise RuntimeError(f"Unexpected JSP resolver reference response: {item}")
            if case[1] == "/deferredInput.jsp" and item[2].strip() != (
                    b"items=[first][second]\ntokens=[green][blue]\nscript=firstsecond"):
                raise RuntimeError(f"Unexpected JSP iteration input reference response: {item}")
            if item[0] == 200 and case[1].startswith(("/objects?sql=source&", "/objects?sql=invalidContext")):
                required = {b"type=java.lang.ClassCastException"}
                if case[1].startswith("/objects?sql=source&"):
                    required.update((b"named=3,3", b"binding=true:true"))
                if not required.issubset(item[2].splitlines()):
                    raise RuntimeError(f"Unexpected JSP JNDI reference response: {item}")
            if case[1] == "/scriptUrlContext.jsp" and item[2].splitlines() != [
                    b"context=jakarta.servlet.jsp.JspTagException",
                    b"path=jakarta.servlet.jsp.JspTagException",
                    b"redirect=jakarta.servlet.jsp.JspTagException", b"committed=false"]:
                raise RuntimeError(f"Unexpected JSTL URL context reference response: {item}")
            if case[1] == "/loopGetters.jsp" and item[2].strip() != b"bean=17/17;map=23/23;entry=42/42;":
                raise RuntimeError(f"Unexpected loop property reference response: {item}")
            if case[1] == "/getters.jsp" and item[2].strip() != b"child:17:true:next:":
                raise RuntimeError(f"Unexpected JSP getter reference response: {item}")
        error_pages = {"/failed.jsp?i=0", "/failed.jsp?i=x"}
        error_pages.update("/writerStrict.jsp?text=" + "x" * n for n in (1023, 1024, 1025))
        if any(item[0] != (404 if path in private_paths else 500 if path in error_pages
                           else 302 if path.startswith(("/urls.jsp?go=true", "/scriptTransfer.jsp?action=redirect")) else 200)
               for (_, path), item in zip(cases, expected)) or expected[2][2] != ("こんにちは\nname=A / example\n"
                   "ab:true:false::-123:0\nfalse:true:false:false:true\n"
                   "true:false:true:true:false:false:true\n").encode():
            errors = [(path, item[0], item[2][:200]) for (_, path), item in zip(cases, expected)
                      if item[0] >= 400 and path not in private_paths]
            raise RuntimeError(f"Tomcat JSP rendering failed: {errors or expected[2]}")
    if jsp_file_probe:
        pages = (b"page /WEB-INF/page.jsp inherited local", b"second /another.jsp inherited null",
                 b"jsp /original.jsp inherited null")
        for result, page in zip(expected, pages):
            if result[0] != 200 or result[6].splitlines() != [
                    b"relative missing ServletJspFileProbe true false true", page, b"closed"]:
                raise RuntimeError(f"Tomcat JSP registration failed: {expected}")
    if servlet_probe:
        if ([status for status, _ in expected] != [200] * 6 + [403]
                or b"filtered eager:new+:two:1" not in expected[1][1]
                or b"eager fixed supplied true true true true true rejected closed" not in expected[0][1]
                or b"lazy:new+:three:1" not in expected[0][1]
                or b"supplied:kept:one:1" not in expected[2][1]
                or b"lazy:new+:three:2" not in expected[3][1]
                or expected[5][1] != b"asset\n"):
            raise RuntimeError(f"Tomcat servlet registration failed: {expected}")
    if filter_probe:
        if (any(status != 200 for status, _ in expected)
                or b"instance:first:kept+:1 declared:xml:new+:1 type:middle:new+:1 named:last:new+:1" not in expected[0][1]
                or b"true true 4 rejected closed" not in expected[0][1]
                or b"instance:" in expected[2][1]):
            raise RuntimeError(f"Tomcat filter registration failed: {expected}")
    if listener_probe:
        if (any(status != 200 for status, _ in expected)
                or b"ready constructor invalid missing" not in expected[0][1]
                or b"+instance1 +class1 +named1 +late1" not in expected[0][1]
                or b"-late -named -class -instance" not in expected[1][1]
                or b"create session-attr rotate destroy closed" not in expected[0][1]):
            raise RuntimeError(f"Tomcat listener probe failed: {expected}")
    if listener_context_probe:
        getter = b"allowed" if options in (["--dynamic-listener-context"], ["--servlet5-on6-listener-context"]) else b"restricted"
        result = (
            b"initializer:false:true:true:true\n"
            b"declared:true:true:false:true\n"
            b"programmatic:true:startup:true:false:true\n"
            b"mutations:restricted:restricted:restricted:restricted\n"
            b"getters:restricted:restricted:restricted:" + b":".join([getter] * 9) + b"\n"
            b"second:true:shared\n"
            b"filter:false:true\n"
            b"servlet:false:true\n"
            b"request:true:shared:allowed:restricted:true:true:true:true\n"
            b"include:null\n"
            b"include:path\n"
        )
        if expected != [(200, result)]:
            raise RuntimeError(f"Tomcat listener context probe failed: {expected}")
        if getter == b"restricted":
            # The reference server implements Servlet 4 or 5. unjw uses the
            # Servlet 6 getter rules even for those descriptors.
            print("DIFFERENCE: unjw permits the nine Servlet 6 getters on legacy deployments")
            old = b"getters:" + b":".join([b"restricted"] * 12) + b"\n"
            new = b"getters:restricted:restricted:restricted" + b":allowed" * 9 + b"\n"
            expected = [(200, result.replace(old, new, 1))]
    if request_listener_failure_probe:
        initial = b"init-first;init-failure;error-attribute:init:true;"
        destruction = b"init-first;init-failure;init-last;service;destroy-last;destroy-failure;error-attribute:destroy:true;"
        failure = (500, None, b"default error report", True)
        success = (201, "preserved", b"service response", True)
        if expected != [failure, (200, None, initial, True), failure,
                        (200, None, destruction, True), success, (200, None, destruction, True),
                        success, (200, None, destruction, True)]:
            raise RuntimeError(f"Tomcat request listener failure probe failed: {expected}")
    if request_attribute_failure_probe:
        trace = (
            b"first:add:one;middle:true:one;dynamic:add:one;last:true:one;"
            b"first:replace:one;middle:true:two;dynamic:replace:one;last:true:two;"
            b"first:remove:two;middle:true:null;dynamic:remove:two;last:true:null;"
        )
        success = (201, "true", b"handler completed", True)
        failure = (500, None, b"default error report", True)
        snapshot = (200, None, trace, True)
        async_failure = (500, "true", b"handler completed", True)
        async_trace = trace + b"exception-event:replace;" * 4 + b"async-error:true:true;async-complete;"
        result = [success, (200, None, trace + b"exception-event:remove;" * 4, True),
                  failure, snapshot, success, snapshot]
        if options == ["--request-attribute-failure"]:
            result += [async_failure, (200, None, async_trace, True)]
        result += [success, (200, None, async_trace, True),
                   failure, (200, None, trace + b"async-complete;", True)]
        if expected != result:
            raise RuntimeError(f"Tomcat request attribute listener failure probe failed: {expected}")
    if scope_attribute_failure_probe:
        def events(scope, changes):
            return "".join(f"{scope}:{listener}:{kind}:{value}:{current}:true;"
                           for kind, value, current in changes
                           for listener in ("first", "middle", "dynamic", "last"))

        changes = [("add", "one", "one"), ("replace", "one", "two"), ("remove", "two", "null")]
        context = events("context", changes) + "context-cleared:true:true"
        session = (
            events("session", changes + [("add", "last-value", "last-value")])
            + "session-destroyed:true;"
            + events("session", [("remove", "last-value", "invalidating")])
            + "request-unaffected:true"
        )
        if expected != [(200, context.encode()), (200, session.encode())]:
            raise RuntimeError(f"Tomcat context/session attribute listener probe failed: {expected}")
    if session_binding_failure_probe:
        replacement = (b"bound:first:true:null;add:first:first:true;returned;"
                       b"unbound:first:null:replacement;replace:first:replacement:false;returned;current:replacement;")
        removal = (b"bound:direct:true:null;add:direct:direct:true;unbound:direct:direct:null;threw:true;"
                   b"bound:safe:true:null;add:safe:safe:true;unbound:safe:safe:null;remove:safe:null:true;current:null;")
        invalidation = (b"bound:expired:true:null;add:expired:expired:true;unbound:expired:expired:invalid;"
                        b"threw:true;current:invalid;")
        listeners = (b"bound:one:true:null;add:one:one:true;bound:two:true:one;unbound:one:null:two;"
                     b"replace:two:two:true;replace:two:two:false;unbound:two:two:invalid;remove:two:invalid:true;current:invalid;")
        if expected != [(200, body + b"request-unaffected:true")
                        for body in (replacement, removal, removal, invalidation, listeners)]:
            raise RuntimeError(f"Tomcat session binding failure probe failed: {expected}")
    if security_probe:
        if ([status for status, _ in expected] != [200, 401, 403, 200, 302, 403, 401, 200, 200] * 2 + [403, 403]
                or expected[0][1] != b"true 1 true closed GET\n"):
            raise RuntimeError(f"Tomcat dynamic security probe failed: {expected}")
    if upload_probe:
        for (method, path), result in zip(cases, expected):
            if path == "/missing":
                markers = [b"unavailable"]
            elif path == "/delete":
                markers = [b"deleted=-2:127:0"]
            elif method == "GET":
                markers = [b"bytes=0:127:255:-1\ndeleted=true"]
            else:
                markers = [b"note=3:233:65533:90 raw=195", b"size=3 name=data.bin", b"saved=true",
                           b"retained=127:0", b"second=127:255"]
                if path == "/retry":
                    markers.append(b"retry=0")
            if result[0] != 200 or any(marker not in result[6] for marker in markers):
                raise RuntimeError(f"Tomcat upload probe failed for {path}: {result}")
    if tempdir_probe:
        for result, marker in zip(expected, (b"new=true", b"read=123:-1\ndeleted=true\nleft=true")):
            if (result[0] != 200 or marker not in result[6]
                    or b"directory=true:true:true:true:true" not in result[6]
                    or b"binding=true:true:true" not in result[6]):
                raise RuntimeError(f"Tomcat temporary directory probe failed: {expected}")
    if options in (["--ordered"], ["--legacy-ordered"]):
        markers = (b"libraries=[Beta.jar, Alpha.jar]", b"enumerated=true", b"identity=true:true",
                   b"scis=true:true:null", b"params=present:present:null", b"live-list=true",
                   b"replaced=true", b"removed=true:true")
        if expected[0][0] != 200 or any(marker not in expected[0][6] for marker in markers):
            raise RuntimeError(f"Tomcat ordered libraries probe failed: {expected}")
    if options == ["--legacy-api"] and (expected[0][0] != 202 or b"present 1" not in expected[0][6]):
        raise RuntimeError(f"Tomcat legacy API probe failed: {expected}")
    if options == ["--servlet-api"] and (expected[0][0] != 200 or b"1 2 2 3 4 5 6" not in expected[0][6]):
        raise RuntimeError(f"Tomcat Servlet API probe failed: {expected}")
    if lifecycle_probe:
        start, end = (b"context gate", b"new init service destroy") if options == ["--lifecycle-complete"] else (
            b"listener context filter gate", b"new base worker init service destroy base-end worker-end")
        if options == ["--lifecycle-xml"]:
            end = b"new base xml init service destroy base-end xml-end"
        done = start + b" " + end + b"\n"
        if expected != [(200, start + b"\n"), (404, None), (200, done), (404, None), (200, done)]:
            raise RuntimeError(f"Tomcat lifecycle probe failed: {expected}")
    if roles_probe:
        legacy = options == ["--legacy-roles"]
        wildcard = [200, 200, 403, 200, 200] + ([403, 403] if legacy else [200, 200])
        run_as = b"run as null" if legacy else b"run as report"
        statuses = wildcard + [200] * 7 + [403, 403, 403, 200, 403, 403, 403] + wildcard + [401]
        if ([status for status, body in expected] != statuses
                or b"rejected rejected rejected " not in expected[0][1]
                or run_as not in expected[0][1]
                or b"reader true false false" not in expected[0][1]
                or b"stars false false true" not in expected[4][1]
                or b"closed" not in expected[0][1]):
            raise RuntimeError(f"Tomcat role declaration probe failed: {expected}")
    if options == ["--locales"]:
        if any(item[0] != 200 or b"true\ntrue\n" not in item[6] for item in expected):
            raise RuntimeError(f"Tomcat locale probe failed: {expected}")
        overflows = [index for index, item in enumerate(expected)
                     if item[6].startswith(b"java.lang.IllegalArgumentException:")]
        expected_overflows = {None: [2, 3, 4, 7], 2: [1, 2], 0: [0, 1, 2], -1: []}
        if overflows != expected_overflows[locale_limit]:
            raise RuntimeError(f"Unexpected Tomcat locale limits: {overflows}")
        if standard_locales and (b"zh:Hant:TW:" not in expected[-3][6]
                                 or b"u-nu-hanidec" not in expected[-3][6]
                                 or b"tlh:" not in expected[-2][6]):
            raise RuntimeError(f"Tomcat standard locale parser not active: {expected[-3:]}")
    if options == ["--parameters"]:
        markers = {
            "/params/shared": b"after nested [replacement,",
            "/params/raw-default": b"invalid parameters",
            "/params/raw-latin": "first café au lait".encode(),
            "/params/raw-utf8": "first café au lait".encode(),
            "/params/raw-sjis": "first 日本".encode(),
        }
        for (_, path), result in zip(cases, expected):
            if result[0] != 200 or markers.get(path, b"first ") not in result[6]:
                raise RuntimeError(f"Tomcat parameter probe failed for {path}: {result}")
    if availability_probe:
        statuses = [200, 404, 503, 404, 404, 404, 503, 404, 503, 404, 200, 200, 200, 200]
        if dynamic_availability:
            statuses.insert(9, 200)
            statuses[6:6] = [404, 404]
            if b"independent" not in expected[11][6]:
                raise RuntimeError("Second registration incorrectly suspended")
        if ([item[0] for item in expected] != statuses
                or b"attempt 2" not in expected[-3][6] or b"init 2" not in expected[-2][6]
                or b"starts 1 attempts 2 destroyed 1" not in expected[-1][6]):
            raise RuntimeError(f"Tomcat availability probe failed: {expected}")
    if options == ["--library-loader"]:
        body = expected[0][6]
        if (expected[0][0] != 200 or body.count(b"defined true") != 3
                or body.count(b"origin true") != 3 or body.count(b"isolated true") != 3
                or b"package library-one true" not in body
                or any(b"calls " + name + b":41 " + name + b":42" not in body
                       for name in (b"App", b"First", b"Second"))
                or expected[1][6] != body):
            raise RuntimeError(f"Tomcat URLClassLoader probe failed: {expected}")
    if options == ["--libraries"]:
        if (any(result[0] != 200 for result in expected[:-len(private_paths)])
                or b"loader true true" not in expected[0][6]
                or b"class URL true true true" not in expected[0][6]
                or b"immediate true true true true 3 true true true" not in expected[0][6]
                or b"Direct class Direct" not in expected[0][6]
                or b"application class true true true" not in expected[0][6]
                or b"library class asset true true true true" not in expected[0][6]
                or b"dependency class true true" not in expected[0][6]):
            raise RuntimeError(f"Tomcat library probe did not run successfully: {expected}")
    if session_probe:
        markers = [b"other true 42 hello", b"local true true true", b"name parameter cannot be null"]
        if distributed:
            markers.extend([b"Non-serializable attribute [item]", b"before true 1 0 0", b"after true 1 0"])
        else:
            markers.extend([b"accepted", b"before false 1 1 1", b"after true 1 1"])
        if any(item[0] != 200 or any(m not in item[6] for m in markers) for item in expected):
            raise RuntimeError(f"Tomcat session probe failed: {expected}")
    if options == ["--jsp-descriptor"]:
        markers = [b"shared true", b"urn:example:tags", b"patterns [*.jspx]",
                   b"patterns [/views/*]", b"sizes 1 2"]
        if any(item[0] != 200 or any(m not in item[6] for m in markers) for item in expected):
            raise RuntimeError(f"Tomcat JSP descriptor probe failed: {expected}")
    if mounted:
        check_static_connection(port, prefix)
        if ([r[0] for r in expected] != [200]*5 + [302, 200, 302, 200, 409] + [404]*4 + [302] + [200]*(5 + len(relative_paths))
                or f"source {prefix}/api/fail".encode() not in expected[9][3]
                or expected[4][2] != prefix or f"{mount}|{mount}|{prefix}".encode() not in expected[0][3]
                or expected[14][1] != prefix + "/;jsessionid=abc?z=1"
                or f"{mount}|{mount}|{escaped}".encode() not in expected[18][3]):
            raise RuntimeError(f"Tomcat mounted WAR failed: {expected}")
    if options == ["--context-lookup"]:
        for (_, path), result in zip(cases, expected):
            markers = [b"no jsp true", b"server true true", b"/ self", ("shared " + path).encode(),
                       b"push false", b"CoOkIe2 true", b"null header"]
            if result[0] != 200 or any(marker not in result[6] for marker in markers):
                raise RuntimeError(f"Tomcat context lookup failed for {path}: {result}")
    if options == ["--reflection-adapters"]:
        if any(r[0] != 200 or r[6] != b"cd/4/NumberFormatException/null/argument/7/T/true/true/java.lang.Number" for r in expected):
            raise RuntimeError(f"Tomcat reflection probe failed: {expected}")
    if options == ["--request-identity"]:
        # ServletRequest.getProtocolRequestId() requires an empty string for
        # HTTP/1.x. Tomcat 11.0.27 returns null. Keep all identity checks.
        for _, detail in expected[0]:
            if detail[2:] not in (["null", "true", "false"], ["", "true", "true"]):
                raise AssertionError(f"unexpected Tomcat protocol ID: {detail}")
            detail[2:] = ["", "true", "true"]
    if options == ["--http-methods"] and expected[-1] != (200, None, None, b"PATCH:body"):
        raise RuntimeError(f"Tomcat method override failed: {expected}")
    if options == ["--filter-bases"]:
        if ([item[0] for item in expected] != [200, 200, 202, 200]
                or b"outer/mode/active/1" not in expected[0][6]
                or b"endpoint" not in expected[1][6] or b"endpoint" in expected[2][6]
                or b"config reads=3" not in expected[0][6]
                or b"null request=true" not in expected[3][6]
                or b"null not HttpServletResponse" not in expected[3][6]):
            raise RuntimeError(f"Tomcat filter probe failed: {expected}")
if options in (["--library-loader"], ["--libraries"], ["--mime-types"]):
    # Both server variants must work without the build-time WAR and class tree.
    (root / "app.war").rename(root / "saved.war")
    (root / "app").rename(root / "saved")
failed = False
for artifact in ("app.wasm", "app.component.wasm"):
    mismatches = 0
    env = None
    if tempdir_probe:
        temporary = root / (artifact + ".tmp")
        temporary.mkdir()
        env = dict(os.environ, TMPDIR=str(temporary))
    # A cold single-CPU AOT compile can take minutes for large reflection tables.
    # Keep request deadlines and the reference server timeout independent.
    path = root / artifact
    startup = 900 if (pages_probe or options == ["--reflection-adapters"]) and path.stat().st_size >= 32 * 1024**2 else 90
    if security_probe:
        target = "/rules?value=a%2Fb+%26"
        for flags, response in [([], (403, None)), (["--https-redirect-origin", ""], (302, target))]:
            with server([cli, "run", "--listen", "127.0.0.1:0", "--realm", realm, *flags, path]) as port:
                actual = request(port, "PUT", (target, None))
                if actual != response:
                    raise RuntimeError(f"{artifact} transport redirect {flags}: {actual} != {response}")
    with server([cli, "run", "--listen", "127.0.0.1:0", *runtime_options, path],
                env=env, startup_timeout=startup) as port:
        if mounted:
            check_static_connection(port, prefix)
        if ("GET", "/requestGetters.jsp") in cases:
            # Tomcat 11.0.27 RecordELResolver fails on the package-private
            # MappingImpl record. Check the public interface independently.
            mapping = observe(port, "GET", "/mappingGetters.jsp")
            if mapping[0] != 200 or mapping[2].strip() != b"mapping=true:true:true:true":
                raise RuntimeError(f"{artifact} JSP mapping getters: {mapping}")
        for case, reference in zip(cases, expected):
            cold_jdbc = pages_probe and case[1] == "/objects?sql=query&id=0"
            if cold_jdbc:
                started = time.monotonic()
            try:
                actual = observe(port, *case)
            except TimeoutError as error:
                raise TimeoutError(f"{artifact} timed out on {case}") from error
            if cold_jdbc:
                print(f"{artifact} JDBC query {time.monotonic() - started:.3f}s")
            if case[1] == "/scriptNamedNamespace.jspx":
                # Pages permits a QName in jsp:attribute. DynamicAttributes
                # takes its namespace URI, even when Jasper drops the URI.
                named = b"[urn:second:body=named]<empty>end!"
                jasper = b"[null:body=named]<empty>end!"
                if reference[2] not in (jasper, named) or actual[2] != named:
                    raise RuntimeError(f"{artifact} dynamic attribute URI: {reference}, {actual}")
                reference = (*reference[:2], named, reference[3])
            if pages_probe and case[1].startswith("/scriptCatch.jsp"):
                indexed = b"indexed=true" if "?mode=" in case[1] else b"indexed=false"
                if (b"skipped=true" not in actual[2] or actual[2].count(indexed) != 2
                        or any(b"missing=true:" + n not in actual[2] for n in (b"1", b"2"))):
                    raise RuntimeError(f"{artifact} loop property resolution: {actual}")
            if case[1] == "/scriptRaw.jspx?q=expanded&mode=direct":
                # JSP 4.0 §2.2 excludes tag-dependent template content from EL.
                # Jasper evaluates XML attributes in the three raw bodies.
                evaluated = b'<item key="expanded"/>'
                literal = b'<item key="${param.q}"/>'
                if (reference[0] != 200 or reference[2].count(evaluated) != 4
                        or reference[2].count(b'${param.q}') != 2
                        or b'<jsp:expression>2+3</jsp:expression>' not in reference[2]):
                    raise RuntimeError(f"unexpected Jasper tagdependent output: {reference}")
                reference = (*reference[:2], reference[2].replace(evaluated, literal, 3), reference[3])
            if pages_probe and case[1].startswith("/imports.jsp?path=importSample.txt&"):
                # The repeated static include in Tags 3.0.1 can leak the bytes
                # directly to the page. Check the original bytes, encoding and
                # position independently. unjw must always populate var.
                sample = pathlib.Path(__file__).with_name("importSample.txt").read_bytes()
                latin = sample.decode("latin-1").encode("utf-8")
                captured = b"\ndynamic=false:[" + latin + b"]\n"
                leaked = b"\n" + latin + b"dynamic=false:[]\n"
                if actual[2].count(captured) != 1 or leaked in actual[2]:
                    raise RuntimeError(f"{artifact} c:import did not capture the bytes: {actual}")
                if reference[2].count(leaked) == 1:
                    print(f"{artifact} reference wrote the repeated include outside var")
                    reference = (*reference[:2], reference[2].replace(leaked, captured), reference[3])
            if pages_probe and case[1].startswith("/xmlTags.jsp?"):
                # Jakarta Tags x:forEach starts with the first item. The Tags
                # 3.0.1 iterator advances its XPath context while skipping.
                first = b"[one:0/false:item:A &amp; B][three:2/true:item:C]"
                advanced = b"[two:0/false:item:Z][three:2/true:item:C]"
                if actual[2].count(first) != 1:
                    raise RuntimeError(f"{artifact} incorrect x:forEach step: {actual}")
                if reference[2].count(advanced) == 1:
                    reference = (*reference[:2], reference[2].replace(advanced, first), reference[3])
            if pages_probe and case[1].startswith("/setTimeZone.jspx"):
                # JSTL reflection cannot invoke ZoneInfo.setRawOffset on a
                # stock modular JDK. unjw invokes the public TimeZone API.
                initial, _, update = reference[2].partition(b"|")
                original = initial.split(b":")[-2]
                if update not in (b"true:" + original, b"false:3600000"):
                    raise RuntimeError(f"unexpected reference zone update: {reference}")
                reference = (*reference[:2], initial + b"|false:3600000", reference[3])
            if pages_probe and case[1].startswith("/requestEncoding.jspx?"):
                # ServletRequest.setCharacterEncoding has no effect after
                # reading parameters. Tomcat changes just the reported name.
                before = "ISO-8859-1:false" if case[1].endswith("?existing") else ":true"
                prefix = f"initial={before}|explicit=UTF-8:é|late="
                if reference[2] != (prefix + "ISO-8859-1:é").encode():
                    raise RuntimeError(f"unexpected reference request encoding: {reference}")
                reference = (*reference[:2], (prefix + "UTF-8:é").encode(), reference[3])
            if pages_probe and case[1].startswith(("/urls.jsp?go=true", "/scriptTransfer.jsp?action=redirect")):
                if reference != (302, "/next?from=A+B&prior=v", b""):
                    raise RuntimeError(f"unexpected reference redirect: {reference}")
            if reference != actual:
                print(artifact, case, "expected", reference, "unjw", actual, sep="\n")
                mismatches += 1
        if pages_probe:
            # JSP 5.6 requires the same encoding for named attributes.
            # Use Tomcat's ordinary value attribute as the reference because
            # Jasper 11.0.27 concatenates a named value without encoding it.
            for (method, path), reference in zip(cases, expected):
                page, _, query = path.partition("?")
                named = {"/arguments.jsp": "/argumentsBody.jsp",
                         "/pass.jspx": "/passBody.jspx"}.get(page)
                if named:
                    actual = observe(port, method, named + ("?" + query if query else ""))
                    if reference[0] != 200 or actual != reference:
                        raise RuntimeError(f"{artifact} {named} {query} {actual} != {reference}")
            # Pages are already compiled. This query must never suppress rendering,
            # even though Jasper interprets it as a precompilation request.
            reference = observe(port, "GET", "/hello.jsp?name=ordinary")
            if reference[0] != 200 or b"name=ordinary" not in reference[2]:
                raise RuntimeError(f"{artifact} missing JSP body: {reference}")
            for query in ("jsp_precompile", "jsp_precompile=true", "jsp_precompile=false",
                          "jsp_precompile=", "jsp_precompile=other", "q=jsp_precompile",
                          "xjsp_precompile=true"):
                actual = observe(port, "GET", "/hello.jsp?" + query + "&name=ordinary")
                if actual != reference:
                    raise RuntimeError(f"{artifact} suppressed JSP for {query}: {actual}")
            print(f"PASS {artifact} ordinary JSP rendering with jsp_precompile (7 requests)")
        if tempdir_probe:
            live = list(temporary.glob("unjw-upload-*"))
            if len(live) != 1 or not (live[0] / "cleanup.bin").is_file():
                raise RuntimeError(f"Missing deployment file in {temporary}")
            if os.name == "posix" and live[0].stat().st_mode & 0o077:
                raise RuntimeError(f"Deployment directory permissions are too broad: {live[0]}")
    if tempdir_probe and list(temporary.glob("unjw-upload-*")):
        raise RuntimeError(f"Servlet temporary directory survived shutdown: {temporary}")
    if mismatches:
        failed = True
    else:
        print(f"PASS {artifact} ({len(cases)} requests)")
sys.exit(int(failed))
