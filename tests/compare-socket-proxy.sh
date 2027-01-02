#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/SocketProxyProbe.java
jar cfe "$work/app.jar" SocketProxyProbe -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
python3 - "$java" "$cli" "$work" <<'PY'
import difflib
import socket
import subprocess
import sys

java, cli, work = sys.argv[1:]
def exchange(conn, kind, unresolved, early):
    conn.settimeout(5)
    with conn.makefile("rb") as stream:
        host = b"example.invalid" if unresolved else b"127.0.0.1"
        if kind == "socks":
            assert stream.read(4) == bytes([5, 2, 0, 2])
            conn.sendall(bytes([5, 0]))
            target = bytes([3, len(host)]) + host if unresolved else bytes([1, 127, 0, 0, 1])
            request = bytes([5, 1, 0]) + target + (9876).to_bytes(2, "big")
            assert stream.read(len(request)) == request
            conn.sendall(bytes([5, 0, 0, 1, 127, 0, 0, 1, 3, 4]))
        if kind == "http":
            assert stream.readline() == b"CONNECT " + host + b":9876 HTTP/1.1\r\n"
            while stream.readline() not in (b"\r\n", b""):
                pass
            conn.sendall(b"HTTP/1.1 200 Connection established\r\n\r\n" + (b"Z" if early else b""))
        received = stream.read(1)
        assert received == b"A", (kind, unresolved, received)
        conn.sendall(b"B")

def run(listener, cmd, early=False):
    with subprocess.Popen(cmd + [str(listener.getsockname()[1])] + (["early"] if early else []), stdout=subprocess.PIPE,
                          text=True) as process:
        try:
            for kind in ("direct", "socks", "http"):
                for unresolved in ([False] if kind == "direct" else [False, True]):
                    with listener.accept()[0] as conn:
                        exchange(conn, kind, unresolved, early)
            output, _ = process.communicate(timeout=5)
            if process.returncode:
                raise SystemExit(process.returncode)
            return output.splitlines(True)
        except Exception:
            print(process.communicate(timeout=3), file=sys.stderr)
            raise
        finally:
            if process.poll() is None:
                process.kill()

with socket.socket() as listener:
    listener.bind(("127.0.0.1", 0))
    listener.listen()
    listener.settimeout(15)
    expected = run(listener, [java, "-jar", work + "/app.jar"])
    actual = run(listener, [cli, "run", work + "/app.wasm", "--"])
    if expected != actual:
        sys.exit("".join(difflib.unified_diff(expected, actual, "OpenJDK", "unjw")))
    assert run(listener, [cli, "run", work + "/app.wasm", "--"], True) == expected
PY
echo "PASS SocketProxyProbe (Java $version)"
