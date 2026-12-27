"""Observe the guest's configuration reads independently of its return values."""
import ctypes
import ctypes.util
import statistics
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import time

cli, wasm, version = sys.argv[1:4]
equivalent = sys.argv[4:] == ["--equivalent"]
configs = {
    "logging": "test.loaded=yes",
    "net": "http.proxyHost=proxy.invalid",
    "jaxp": "javax.xml.accessExternalStylesheet=file",
}
libc = ctypes.CDLL(None, use_errno=True)
OPEN, CLOSE_READ, OVERFLOW, DIRECTORY = 0x20, 0x10, 0x4000, 0x40000000


def opened(fd):
    names = []
    while True:
        try:
            data = os.read(fd, 65536)
        except BlockingIOError:
            return names
        pos = 0
        while pos < len(data):
            _, mask, _, length = struct.unpack_from("iIII", data, pos)
            pos += 16
            if mask & OVERFLOW:
                raise RuntimeError("inotify queue overflow")
            # The descriptor-relative lookup also opens the watched directory.
            if mask & OPEN and not mask & DIRECTORY:
                names.append(os.fsdecode(data[pos:pos + length].rstrip(b"\0")))
            pos += length


def bundled(name):
    """Reconstruct the exact bytes returned by Configuration::bundled."""
    block = Path("src/runtime_data/configuration", name + ".properties.lz4").read_bytes()
    bit = 1 << ("8", "11", "17", "21", "25").index(version)
    if not block[0] & bit:
        return None
    length = int.from_bytes(block[1:3], "little")
    data = ctypes.create_string_buffer(length)
    lz4 = ctypes.CDLL(ctypes.util.find_library("lz4") or "liblz4.so.1")
    if lz4.LZ4_decompress_safe(block[3:], data, len(block) - 3, length) != length:
        raise ValueError(name)
    rows = data.raw
    pos = 0
    output = bytearray()
    while pos < length:
        end = rows.index(b"\n", pos + 1) + 1
        if rows[pos] & bit:
            output += rows[pos + 1:end]
        pos = end
    return output


with tempfile.TemporaryDirectory() as tmp:
    base = Path(tmp)
    home = base / "home"
    home.mkdir(mode=0o555)
    profile = base / "profile"
    conf = profile / "unjw" / ("lib" if version == "8" else "conf")
    conf.mkdir(parents=True)
    for name, value in configs.items():
        data = bundled(name) if equivalent else (value + "\n").encode("ascii")
        if data is not None:
            (conf / (name + ".properties")).write_bytes(data)
    conf.chmod(0o555)
    fd = libc.inotify_init1(os.O_NONBLOCK | os.O_CLOEXEC)
    try:
        if fd < 0 or libc.inotify_add_watch(fd, os.fsencode(conf), OPEN | CLOSE_READ) < 0:
            raise OSError(ctypes.get_errno(), "inotify")
        # Warm up both paths, then balance ordering across four measured pairs.
        samples = {}
        order = [False, True] if not equivalent else [False, True] + [False, True, True, False] * 2
        for run, user in enumerate(order):
            # No Java executable on PATH, JAVA_HOME, inherited application settings or mounts.
            env = {"PATH": "", "HOME": str(home)}
            if user:
                env["XDG_CONFIG_HOME"] = str(profile)
            for api in ("none", *configs):
                start = time.monotonic_ns()
                result = subprocess.check_output(
                    [cli, "run", "--allow-dir", "", "--allow-outgoing", "", wasm, "--", api],
                    env=env, text=True)
                elapsed = time.monotonic_ns() - start
                reads = opened(fd)
                flag, first, repeat = map(int, result.split())
                expected = user and api != "none"
                files = [api + ".properties"] if expected and (conf / (api + ".properties")).is_file() else []
                if reads != files or flag != int(expected and not equivalent):
                    raise AssertionError((version, user, api, reads, files, result))
                if equivalent:
                    if run >= 2:
                        samples.setdefault((api, user), []).append((elapsed, first, repeat))
                    continue
                print(f"Java {version} user={user} {api}: opens={len(reads)} "
                      f"process_ms={elapsed/1e6:.3f} first_ns={first} repeat_ns={repeat}", flush=True)
        for (api, user), values in samples.items():
            elapsed, first, repeat = map(statistics.median, zip(*values))
            source = "profile" if user else "bundled"
            if api != "none" and not (conf / (api + ".properties")).exists():
                source = "absent"
            print(f"Java {version} {source} {api}: process_ms={elapsed/1e6:.3f} "
                  f"first_ns={first} repeat_ns={repeat}", flush=True)
        if (home / ".config/unjw").exists():
            raise AssertionError("unexpected configuration directory")
    finally:
        if fd >= 0:
            os.close(fd)
        conf.chmod(0o755)
        home.chmod(0o755)
