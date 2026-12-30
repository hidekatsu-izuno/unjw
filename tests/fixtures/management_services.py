"""Run each management configuration cold and in reverse order from a shared cache."""
import os
from pathlib import Path
import select
import subprocess
import sys

cli, directory = sys.argv[1:]
work = Path(directory)
cache = work / "cache"


def line(process):
    if not select.select([process.stdout], [], [], 600)[0]:
        raise TimeoutError(process.args)
    value = process.stdout.readline()
    if not value:
        raise RuntimeError(f"guest exited early: {process.poll()} {process.args}")
    return value.decode().rstrip("\r\n")


def network_sockets(pid):
    # Internal Unix socket pairs are not network listeners. Check the
    # process's own descriptors against its network namespace.
    proc = Path(f"/proc/{pid}")
    sockets = set()
    for fd in (proc / "fd").iterdir():
        try:
            target = os.readlink(fd)
        except FileNotFoundError:
            continue
        if target.startswith("socket:["):
            sockets.add(target[8:-1])
    for protocol in ("tcp", "tcp6", "udp", "udp6"):
        table = proc / "net" / protocol
        if not table.exists() and protocol.endswith("6"):
            continue
        for entry in table.read_text().splitlines()[1:]:
            fields = entry.split()
            if fields[9] in sockets:
                yield protocol, fields[1], fields[2], fields[3]


def run(listener, provider):
    wasm = work / f"{listener}-{provider}.wasm"
    net = "127.0.0.1" if listener == "linked" else ""
    args = [cli, "run", "--allow-dir", "", "--allow-process", "", "--allow-incoming", net, "--allow-outgoing", net,
            "--aot-cache-dir", cache, wasm]
    with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=0) as guest:
        try:
            expected = (work / provider).read_text().splitlines() + [listener]
            for want in expected:
                got = line(guest)
                if got != want:
                    raise AssertionError((wasm.name, want, got))
            if sys.platform.startswith("linux"):
                active = list(network_sockets(guest.pid))
                if active:
                    raise AssertionError((wasm.name, "network before opt-in", active))
            guest.stdin.write(b"x")
            guest.stdin.close()
            if listener == "linked":
                port = int(line(guest))
                if sys.platform.startswith("linux"):
                    listening = list(network_sockets(guest.pid))
                    if not any(proto == "tcp" and local == f"0100007F:{port:04X}" and state == "0A"
                               for proto, local, _, state in listening):
                        raise AssertionError(("missing loopback listener", port, listening))
                subprocess.run(["java", "-cp", work / "client", "OptionalJmxClient", str(port)],
                               check=True, timeout=45)
            elif guest.wait(timeout=30) or guest.stdout.read():
                raise AssertionError(f"unexpected local server output or exit: {wasm}")
        finally:
            if guest.poll() is None:
                guest.kill()
    print("PASS", wasm.name, flush=True)


def entries():
    return {p.name: (s.st_ino, s.st_size, s.st_mtime_ns)
            for p in cache.glob("*.cwasm") for s in [p.stat()]}


cases = [("local", "application"), ("linked", "application"),
         ("local", "runtime"), ("linked", "runtime")]
for case in cases:
    run(*case)
cold = entries()
if sys.platform.startswith("linux") and len(cold) != len(cases):
    raise AssertionError(cold)
for case in reversed(cases):
    run(*case)
    if sys.platform.startswith("linux") and entries() != cold:
        raise AssertionError("cache changed on warm run")
