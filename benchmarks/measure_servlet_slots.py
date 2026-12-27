"""Compare one and multiple continuation slots with identical request code."""
import json
import os
import statistics
import subprocess
import time
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.error import URLError

import run_servlet_bench as bench

# A mask below N permutes the range, preserving the expected sum while
# retaining actual loop work for the continuation-slot comparison.
PATH = "/total?scale=2&mask=31"
AFFINE = "/total?scale=2"
COUNT = 192
N = 1 << 22
EXPECTED = str((2 + N * (N - 1) + 2**31) % 2**32 - 2**31).encode()
SERVERS = ("tomcat", "one", "multi")


def prepare(root):
    bench.HTTP_BENCH = root / "http_bench"
    classes = root / "app/WEB-INF/classes"
    classes.mkdir(parents=True)
    run = subprocess.check_call
    run(["gcc", "-O2", "-pthread", bench.BENCH_DIR / "http_bench.c", "-o", bench.HTTP_BENCH])
    for dest, src in [(classes, bench.ROOT / "tests/fixtures/IndependentServlet.java"),
                      (root, bench.BENCH_DIR / "BenchTomcatServer.java")]:
        run(["javac", "--release", "17", "-cp", bench.TOMCAT_JAR, "-d", dest, src])
    war = root / "app.war"
    run(["jar", "cf", war, "-C", root / "app", "."])
    full = root / "multi.wasm"
    run([bench.UNJW, "compile", "--java-version", "25", war, "-o", full])
    # Hide only the optional capability export in a temporary control module.
    # Equal lengths preserve the Wasm section sizes and all function bodies.
    data = full.read_bytes()
    marker = b"unjw-servlet-slots-v1"
    if data.count(marker) != 1:
        raise RuntimeError("Expected one slots export")
    (root / "one.wasm").write_bytes(data.replace(marker, b"unjw-servlet-slots-xx"))
    (root / "cache").mkdir(mode=0o700)


def measure(root, name, order, trace=False, path=PATH):
    port = bench.free_port()
    env = dict(os.environ)
    env.pop("UNJW_TRACE_COMPUTE", None)
    log = root / "server.log"
    if name == "tomcat":
        base = root / f"tomcat-{port}"
        (base / "webapps").mkdir(parents=True)
        cp = f"{root}:{bench.TOMCAT_JAR}:{bench.ANNOTATIONS_JAR}"
        cmd = ["java", "-cp", cp, "BenchTomcatServer", base, root / "app.war", str(port)]
    else:
        cmd = [bench.UNJW, "run", "--max-cpus", "4", "--aot-cache-dir", root / "cache",
               "--listen", f"127.0.0.1:{port}", root / f"{name}.wasm"]
        if trace:
            env["UNJW_TRACE_COMPUTE"] = "1"

    count = 4800 if path == AFFINE else COUNT
    rows = []
    with log.open("w") as stream:
        proc = subprocess.Popen(cmd, stdout=stream, stderr=stream, env=env)
        try:
            deadline = time.monotonic() + 60
            while proc.poll() is None and time.monotonic() < deadline:
                try:
                    status, _, body = bench.fetch_body(port, path)
                except URLError:
                    time.sleep(.05)
                    continue
                if status != 200 or body != EXPECTED:
                    raise RuntimeError((status, body, EXPECTED))
                break
            else:
                raise RuntimeError(log.read_text()[-1500:])
            for c in (4, *order):
                trial = bench.run_http_bench(port, path, c, count // c)
                if trial["ok"] != count or trial["err"] or trial["bytes"] != len(EXPECTED):
                    raise RuntimeError(trial)
                rows.append(trial)
        finally:
            bench.stop_server(proc)
    if trace:
        peak = max((int(line.split("=")[-1]) for line in log.read_text().splitlines()
                    if line.startswith("unjw servlet suspended=")), default=0)
        print(name, "peak suspended", peak, flush=True)
        return peak
    return rows[1:]


def main(root):
    prepare(root)
    affine = {"tomcat": [], "multi": []}
    results = {name: [] for name in SERVERS}
    for i, order in enumerate(((1, 4, 16), (4, 16, 1), (16, 1, 4))):
        for name in SERVERS[i:] + SERVERS[:i]:
            results[name].extend(measure(root, name, order))
            if name in affine:
                affine[name].extend(measure(root, name, order, path=AFFINE))
    for name, rows in affine.items():
        for c in (1, 4, 16):
            group = [r for r in rows if r["c"] == c]
            print("affine", name, c, *(statistics.median(r[k] for r in group)
                                      for k in ("rps", "p99_us")), flush=True)
    for name, rows in results.items():
        for c in (1, 4, 16):
            group = [r for r in rows if r["c"] == c]
            print(name, c, *(statistics.median(r[k] for r in group)
                             for k in ("rps", "p99_us")), flush=True)
    peaks = {name: measure(root, name, (16,), trace=True) for name in ("one", "multi")}
    bench.RESULTS.mkdir(exist_ok=True, parents=True)
    (bench.RESULTS / "servlet_slots.json").write_text(
        json.dumps({"results": results, "peaks": peaks, "affine": affine}, indent=2))


if __name__ == "__main__":
    with TemporaryDirectory() as directory:
        main(Path(directory))
