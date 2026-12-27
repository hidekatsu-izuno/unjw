#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) != Linux ]]; then echo "SKIP inherited TCP requires Linux"; exit 0; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
javac --release 8 -Xlint:-options -d "$work/c" tests/fixtures/InheritedChannelProbe.java
mv "$work/c/InheritedChannelProbe\$Reader.class" "$work/c/Reader.bin"
jar cfe "$work/app.jar" InheritedChannelProbe -C "$work/c" .
target/debug/unjw compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
python3 - "$java" "$work" <<'PYTHON'
import contextlib
import socket
import subprocess
import sys

java, work = sys.argv[1:]


def run(command, kind, order):
    with contextlib.ExitStack() as stack:
        listener = stack.enter_context(socket.socket())
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        peer = stack.enter_context(socket.create_connection(listener.getsockname(), timeout=5))
        channel = listener if kind == "listener" else stack.enter_context(listener.accept()[0])
        peer.sendall(b"A")
        result = subprocess.run(command + [kind, order], stdin=channel, capture_output=True, timeout=900)
        if result.returncode or result.stderr or peer.recv(1) != b"B":
            raise AssertionError((command, kind, order, result.returncode, result.stdout, result.stderr))
        return result.stdout


for kind, order in [("connected", "last"), ("listener", "first")]:
    expected = run([java, "-jar", work + "/app.jar"], kind, order)
    actual = run(["target/debug/unjw", "run", work + "/app.wasm", "--"], kind, order)
    if actual != expected:
        raise AssertionError((kind, order, expected, actual))
    print("PASS inherited TCP", kind, "dynamic caller", order, flush=True)
PYTHON
