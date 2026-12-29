import http.client, os, re, subprocess, sys, tempfile, time
args = sys.argv[3:]
properties = []
while args and args[0].startswith("-D"):
    properties.append(args.pop(0))
with tempfile.TemporaryFile() as log:
    server = subprocess.Popen([sys.argv[1], "run", "--listen", "127.0.0.1:0", *properties, sys.argv[2]],
                              stdout=log, stderr=subprocess.STDOUT)
    try:
        deadline = time.monotonic() + float(os.environ.get("UNJW_STARTUP_TIMEOUT", "30"))
        while time.monotonic() < deadline:
            # Reading must not move the child process's shared write position.
            output = os.pread(log.fileno(), 1024 * 1024, 0)
            match = re.search(rb"Serving HTTP on http://127.0.0.1:(\d+)/", output)
            if match:
                break
            if server.poll() is not None:
                raise RuntimeError(output.decode())
            time.sleep(.1)
        else:
            raise RuntimeError(output.decode())
        cookies = {}
        for target in args or ["/", "/"]:
            # Only the optional client prefix is separated from the request URI.
            client, path = ("", target) if target.startswith("/") else target.split("=", 1)
            if path == "/expired":
                time.sleep(1.25)
            headers = {"Cookie": cookies[client]} if client in cookies else {}
            conn = http.client.HTTPConnection("127.0.0.1", int(match[1]), timeout=float(os.environ.get("UNJW_REQUEST_TIMEOUT", "10")))
            if path.startswith("POST "):
                _, path, form = path.split(" ", 2)
                headers["Content-Type"] = "application/x-www-form-urlencoded"
                conn.request("POST", path, body=form, headers=headers)
            else:
                conn.request("GET", path, headers=headers)
            response = conn.getresponse()
            if client:
                for cookie in response.headers.get_all("Set-Cookie", []):
                    if cookie.startswith("JSESSIONID="):
                        value = cookie.split(";", 1)[0]
                        cookies[client] = value
                if client not in cookies:
                    raise RuntimeError("missing session cookie")
                if path in ("/rotate", "/expired") and cookies[client] == headers["Cookie"]:
                    raise RuntimeError("session ID did not change")
            body = response.read().decode()
            if response.status != 200:
                details = os.pread(log.fileno(), 16384, max(0, os.fstat(log.fileno()).st_size - 16384))
                raise RuntimeError((path, response.status, body, details.decode(errors="replace")))
            print(body.strip())
            conn.close()
    finally:
        server.terminate()
        try:
            server.wait(timeout=10)
        except subprocess.TimeoutExpired:
            server.kill()
            server.wait()
            raise RuntimeError(os.pread(log.fileno(), 8192, 0).decode(errors="replace"))
        log.seek(0)
        expected_line = os.environ.get("UNJW_CAPTURE_LINE")
        for line in log.read().splitlines():
            if expected_line and line.strip() == expected_line.encode():
                print(expected_line)
            if b"sequence released" in line:
                print("sequence released")
            if event := re.search(rb"cdi-(?:part|tool|servlet|context|provider)-(?:true|false)(?:-[0-9]+)?", line):
                print(event.group().decode())
            if event := re.search(rb"cdi-app-[0-9]+-[0-9]+-[0-9]+", line):
                print(event.group().decode())
