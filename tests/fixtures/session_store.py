from contextlib import contextmanager
import hashlib
import http.client
import json
import os
from pathlib import Path
import re
import socket
import struct
import subprocess
import sys
import tempfile
import time

cli, directory, backend = sys.argv[1:4]
provider = sys.argv[4] if len(sys.argv) > 4 else backend
work = Path(directory)


def stored_times(module, cookie):
    # Retain timestamps only. A failed restore can remove the entire record.
    if backend == "jnosql" or module == "plain" or not cookie:
        return None
    key = module + ":" + cookie.partition("=")[2]
    if backend == "redis":
        raw = subprocess.check_output(["redis-cli", "-h", "127.0.0.1", "-p", str(port),
                                       "--raw", "GET", key], timeout=5)[:-1]
    else:
        row = work / "data" / key
        raw = row.read_bytes() if row.exists() else b""
    return struct.unpack(">qqqi", raw[-28:]) if len(raw) >= 28 else None


@contextmanager
def serving(module, path="", access=None):
    with tempfile.TemporaryFile() as log:
        args = (["--session-store", "nosql:" + module, str(work / "app.war")]
                if module in ("other", "direct") else [str(work / (module + ".wasm"))])
        if path in ("/login", "/identity"):
            args = ["--realm", str(work / "realm.json"), *args]
        launched = time.monotonic()
        server = subprocess.Popen([cli, "run", "--listen", "127.0.0.1:0", "--allow-incoming", "127.0.0.1",
                                   *(permissions if access is None else access), *args],
                                  stdout=log, stderr=subprocess.STDOUT)
        try:
            for _ in range(18000 if backend == "jnosql" else 600):
                match = re.search(rb"Serving HTTP on http://127.0.0.1:(\d+)/",
                                  os.pread(log.fileno(), 65536, 0))
                if match:
                    break
                if server.poll() is not None:
                    raise RuntimeError("startup failed")
                time.sleep(.1)
            else:
                raise TimeoutError()
            if backend == "jnosql":
                print(f"{provider} listen {time.monotonic() - launched:.3f}s", flush=True)
            yield int(match[1])
        except Exception:
            print(os.pread(log.fileno(), 65536, 0).decode(errors="replace"), file=sys.stderr)
            raise
        finally:
            server.terminate()
            server.wait(timeout=15)


def request(module, path, expected, cookie=None, *, access=None, status=200):
    with serving(module, path, access) as server_port:
        conn = http.client.HTTPConnection("127.0.0.1", server_port, timeout=180 if backend == "jnosql" else 30)
        timestamps = stored_times(module, cookie)
        start = time.time_ns()
        elapsed = time.monotonic_ns()
        conn.request("GET", path, headers={"Cookie": cookie} if cookie else {})
        response = conn.getresponse()
        body = response.read().decode().strip()
        assert response.status == status, (module, path, response.status, body)
        if expected is not None:
            if body != expected:
                end = time.time_ns()
                drift = (end - start) - (time.monotonic_ns() - elapsed)
                raise AssertionError((module, path, body, "created/accessed/saved/interval",
                                      timestamps, "request ms", start // 10**6, end // 10**6,
                                      "wall clock drift ms", drift // 10**6))
        if path == "/sync":
            # Same process and cookie. A one-shot rejection must not be retried
            # at request end and the next request must reload the old value.
            conn.request("GET", "/", headers={"Cookie": cookie})
            retry = conn.getresponse()
            data = retry.read().decode().strip()
            assert (retry.status, data) == (200, "false/42/x:y/true"), (retry.status, data)
        conn.close()
        return response.getheader("Set-Cookie", "").split(";")[0]


def sticky_sessions():
    def send(server, path, cookie=None):
        conn = http.client.HTTPConnection("127.0.0.1", server, timeout=30)
        try:
            conn.request("GET", path, headers={"Cookie": cookie} if cookie else {})
            response = conn.getresponse()
            body = response.read().decode().strip()
            assert response.status == 200, (path, response.status, body)
            return response.getheader("Set-Cookie", "").split(";")[0], body
        finally:
            conn.close()

    with serving("shop") as first, serving("shop") as second:
        a, _ = send(first, "/set")
        b, _ = send(second, "/scalars")
        assert a and b and a != b
        assert redis("DBSIZE") == "2"
        rotated, _ = send(first, "/rotate", a)
        assert rotated and rotated not in (a, b)
        assert redis("DBSIZE") == "2"
        assert send(second, "/check-scalars", b)[1] == "scalars"
        assert send(first, "/delete", rotated)[1] == "deleted"
        check("shop", b)
        assert send(second, "/delete", b)[1] == "deleted"
        check()
    print("PASS two servers, shared Redis namespace, fixed session routing")


def redis(*args):
    return subprocess.check_output(["redis-cli", "-h", "127.0.0.1", "-p", str(port),
                                    "--raw", *args], text=True, timeout=5).strip()


def command_counts():
    stats = redis("INFO", "commandstats")
    return {op: int(count) for op, count in re.findall(r"cmdstat_([^:]+):calls=(\d+)", stats)
            if op != "info"}


def restart_request(expected, cookie=None):
    before = command_counts()
    result = request("app", "/", expected, cookie)
    changes = {op: n - before.get(op, 0) for op, n in command_counts().items() if n != before.get(op)}
    phase = "restore" if cookie else "create"
    print(f"{provider} {phase} Redis commands {changes}", flush=True)
    return result


def check(namespace=None, cookie=None):
    expected = [] if not cookie else [namespace + ":" + cookie.split("=", 1)[1]]
    if backend == "redis":
        keys = redis("KEYS", "*").splitlines()
        if expected:
            assert int(redis("TTL", expected[0])) > 0
    else:
        keys = [p.name for p in (work / "data").iterdir()]
    assert keys == expected, "unexpected session keys"


def redis_access(number):
    return ["--allow-dir", "", "--allow-outgoing", f"127.0.0.1:{number}", f"-Dprobe.redis.port={number}"]


def denied(command, path, cookie=None):
    # Only change permissions on our disposable child process.
    assert store.poll() is None
    assert f"process_id:{store.pid}" in redis("INFO", "server").splitlines()
    assert redis("ACL", "SETUSER", "default", "-" + command) == "OK"
    try:
        assert not request("shop", path, None, cookie, status=500)
    finally:
        assert redis("ACL", "SETUSER", "default", "+" + command) == "OK"


def wait_until_ms(timestamp):
    # Sleep uses the monotonic clock. A wall-clock correction during the
    # wait can leave the record in the future, so check the actual clock.
    deadline = time.monotonic() + 30
    while time.time_ns() // 10**6 < timestamp:
        if time.monotonic() >= deadline:
            raise TimeoutError("wall clock did not catch up")
        time.sleep(0.05)


def clock_rollback(cookie, read, write):
    # Keep the process alive across the retry and never change the system clock.
    with serving("shop") as server_port:
        def lookup():
            conn = http.client.HTTPConnection("127.0.0.1", server_port, timeout=30)
            try:
                conn.request("GET", "/", headers={"Cookie": cookie})
                response = conn.getresponse()
                body = response.read().decode().strip()
                assert response.getheader("Set-Cookie") is None, "reissued session cookie"
                return response.status, body
            finally:
                conn.close()

        raw = read()
        # An extreme value also exercises the signed subtraction boundary.
        for delay in [None, 3000]:
            saved = 2**63 - 1 if delay is None else time.time_ns() // 10**6 + delay
            future = raw[:-12] + struct.pack(">q", saved) + raw[-4:]
            write(future)
            status, body = lookup()
            assert status == 500, (status, body)
            assert read() == future, "clock rollback deleted or rewrote the session"
        wait_until_ms(saved)
        before = time.time_ns() // 10**6
        status, body = lookup()
        assert (status, body) == (200, "false/42/x:y/true"), (
            status, body, "saved/before/after", saved, before, time.time_ns() // 10**6)
    print("PASS", backend, "clock rollback preserves session and retry restores it")


def failures(cookie):
    key = "shop:" + cookie.split("=", 1)[1]
    # A locally reserved, non-listening port guarantees connection refusal.
    with socket.socket() as unavailable:
        unavailable.bind(("127.0.0.1", 0))
        access = redis_access(unavailable.getsockname()[1])
        assert not request("shop", "/", None, cookie, access=access, status=500)
    check("shop", cookie)
    request("shop", "/", "false/42/x:y/true", cookie)

    # A rejected timeout update must not shorten the persisted session.
    denied("set", "/short", cookie)
    assert int(redis("TTL", key)) > 1
    request("shop", "/", "false/42/x:y/true", cookie)

    cli_args = ["redis-cli", "-h", "127.0.0.1", "-p", str(port)]
    def record():
        return subprocess.check_output([*cli_args, "--raw", "GET", key])[:-1]

    def write_record(data):
        subprocess.run([*cli_args, "-x", "SET", key], input=data, check=True, stdout=subprocess.PIPE)

    clock_rollback(cookie, record, write_record)
    for path in ("/rotate", "/delete"):
        before = record()
        denied("del", path, cookie)
        check("shop", cookie)
        assert record() == before, "failed deletion rewrote the stored session"
        request("shop", "/", "false/42/x:y/true", cookie)

    # Simulate a Template with no native expiry. An expired but structurally
    # valid row must be rejected and deleted even if Redis retained it.
    original = record()
    saved = time.time_ns() // 1_000_000 - 60_000
    expired = original[:-28] + struct.pack(">qqqi", saved - 2, saved - 1, saved, 10)
    subprocess.run([*cli_args, "-x", "SET", key], input=expired, check=True, stdout=subprocess.PIPE)
    assert redis("TTL", key) == "-1"
    assert not request("shop", "/", "missing", cookie)
    check()
    print("PASS Redis row without TTL discarded on expired session lookup")

    # Retain the first field, damage the last one in an otherwise valid entity.
    # DataOutputStream ends the record with three longs and one int.
    raw = original
    start = 2 + len(key) + 2
    stop = len(raw) - 28
    assert raw[start:start + 2] == b"1;" and stop > start + 8
    bad = raw[:stop - 4] + b"999:" + raw[stop:]
    subprocess.run([*cli_args, "-x", "SET", key], input=bad, check=True, stdout=subprocess.PIPE)
    request("shop", "/", "missing", cookie)
    check()


def file_recovery(cookie):
    # The fixture writes two DataOutputStream UTF strings, three longs and an int.
    # Alter only the supplied record. Leave the machine clock unchanged.
    row = work / "data" / ("shop:" + cookie.split("=", 1)[1])
    clock_rollback(cookie, row.read_bytes, row.write_bytes)
    raw = row.read_bytes()
    key_end = 2 + struct.unpack_from(">H", raw)[0]
    created, accessed, saved, interval = struct.unpack_from(">qqqi", raw, len(raw) - 28)
    assert 0 <= created <= accessed <= saved and interval > 0
    # Isolate malformed fields and interval arithmetic from clock corrections
    # between processes. Keep the synthetic row well within its lifetime.
    saved = time.time_ns() // 1_000_000 - 60_000
    created, accessed, interval = saved - 2000, saved - 1000, 1800
    raw = raw[:-28] + struct.pack(">qqqi", created, accessed, saved, interval)
    for times in [
        (-1, accessed, saved, interval),
        (created, created - 1, saved, interval),
        (created, accessed, accessed - 1, interval),
        (1, 1, 1, 1),
    ]:
        row.write_bytes(raw[:-28] + struct.pack(">qqqi", *times))
        request("shop", "/", "missing", cookie)
        check()

    # Milliseconds for a large interval must not wrap in a 32-bit multiply.
    row.write_bytes(raw[:-4] + struct.pack(">i", 2**31 - 1))
    request("shop", "/", "false/42/x:y/true", cookie)
    check("shop", cookie)

    def replace_attributes(data):
        row.write_bytes(raw[:key_end] + struct.pack(">H", len(data)) + data + raw[-28:])

    for data in [b"2;", b"1;1:ni2:421:s", b"1;2147483648:x", b"1;1:ns2147483647:x"]:
        replace_attributes(data)
        request("shop", "/", "missing", cookie)
        check()

    # The entire framing is valid. Skip only the unconvertible scalar.
    for value in [b"i3:bad", b"b3:yes", b"c2:xx", b"?1:x"]:
        replace_attributes(b"1;1:n" + value + b"1:ss3:x:y")
        request("shop", "/", "false/null/x:y/true", cookie)
        check("shop", cookie)
    row.write_bytes(raw)


def exercise():
    new = "true/42/x:y/false"
    saved = "false/42/x:y/true"
    cookie = request("plain", "/set", new)
    assert cookie.startswith("JSESSIONID=")
    check()
    request("plain", "/", "missing", cookie)
    cookie = request("shop", "/set", new)
    assert cookie.startswith("JSESSIONID=")
    check("shop", cookie)
    request("plain", "/", "missing", cookie)
    request("other", "/", "missing", cookie)
    check("shop", cookie)
    assert not request("shop", "/sync", "rejected", cookie)
    rotated = request("shop", "/rotate", saved, cookie)
    assert rotated.startswith("JSESSIONID=") and rotated != cookie
    check("shop", rotated)
    request("shop", "/", "missing", cookie)
    request("shop", "/", saved, rotated)
    if backend == "file":
        file_recovery(rotated)
    request("shop", "/delete", "deleted", rotated)
    check()
    # Keep the realm unchanged. Even a still-valid login must be forgotten.
    salt = os.urandom(16)
    digest = hashlib.pbkdf2_hmac("sha256", b"fixture", salt, 10000)
    user = dict(name="session-user", roles=["reader"], iterations=10000,
                salt=salt.hex(), hash=digest.hex())
    (work / "realm.json").write_text(json.dumps({"users": [user]}))
    original = request("shop", "/set", new)
    logged_in = request("shop", "/login", "session-user/true/true/42", original)
    assert logged_in.startswith("JSESSIONID=") and logged_in != original
    check("shop", logged_in)
    request("shop", "/identity", "null/false/false/42", logged_in)
    request("shop", "/delete", "deleted", logged_in)
    check()
    scalars = request("shop", "/scalars", "scalars")
    check("shop", scalars)
    request("shop", "/check-scalars", "scalars", scalars)
    request("shop", "/delete", "deleted", scalars)
    check()
    if backend == "redis":
        denied("set", "/set")
        check()
        failures(request("shop", "/set", new))
    cookie = request("direct", "/set", new)
    check("direct", cookie)
    request("direct", "/short", saved, cookie)
    if backend == "redis":
        key = "direct:" + cookie.split("=", 1)[1]
        # Redis expiration uses its wall clock. Verify the requested TTL
        # before polling, so a missing or overly long TTL cannot pass.
        ttl = int(redis("PTTL", key))
        assert ttl == -2 or 0 <= ttl <= 1000, ttl
        deadline = time.monotonic() + 10
        while redis("EXISTS", key) != "0":
            if time.monotonic() >= deadline:
                raise AssertionError(("session TTL did not expire", redis("PTTL", key)))
            time.sleep(0.05)
        check()  # Provider TTL must expire even before the next HTTP request.
    else:
        _, _, timestamp, interval = stored_times("direct", cookie)
        assert interval == 1
        wait_until_ms(timestamp + 1000)
    request("direct", "/", "missing", cookie)
    check()
    print("PASS", backend, "opt-in sessions, namespaces, restoration, rotation, invalidation and expiry")


if backend == "file":
    permissions = ["--allow-dir", str(work / "data") + "::/data", "--allow-outgoing", ""]
    exercise()
else:
    with socket.socket() as address:
        address.bind(("127.0.0.1", 0))
        port = address.getsockname()[1]
    permissions = redis_access(port)
    store = subprocess.Popen(["redis-server", "--bind", "127.0.0.1", "--port", str(port),
                              "--dir", str(work), "--save", "", "--appendonly", "no",
                              "--loglevel", "warning"])
    try:
        for _ in range(100):
            if store.poll() is not None:
                raise RuntimeError("Redis exited before startup")
            try:
                with socket.create_connection(("127.0.0.1", port), timeout=1):
                    break
            except OSError:
                time.sleep(.05)
        else:
            raise TimeoutError("Redis startup")
        assert f"process_id:{store.pid}" in redis("INFO", "server").splitlines()
        if backend == "jnosql":
            permissions.extend(["--aot-cache-dir", str(work / "aot")])
            cookie = restart_request("null")
            assert cookie.startswith("JSESSIONID="), "missing session cookie"
            assert redis("DBSIZE") == "1"
            # request() starts a fresh process while Redis keeps the same row.
            restart_request("hello", cookie)
            assert redis("DBSIZE") == "1"
            print("PASS", provider, "Redis session restart")
        else:
            sticky_sessions()
            exercise()
    finally:
        store.terminate()
        store.wait(timeout=10)
