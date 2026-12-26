"""Run with tools/low-load python3 benchmarks/measure-auto-parallel.py."""
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
import http.client
import math
import os
from pathlib import Path
import re
from statistics import median
import subprocess as sp
from tempfile import TemporaryDirectory
from threading import Barrier
import time

from servlet_phases import dispatch_phases

os.chdir(Path(__file__).resolve().parents[1])
cli = Path("target/debug/unjw")
java = os.getenv("UNJW_REFERENCE_JAVA", "java")
repo = Path(os.getenv("MAVEN_REPO_LOCAL", Path.home() / ".m2/repository"))
tomcat = repo / "org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
annotations = repo / "jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"
fixtures = Path("tests/fixtures")
bench = Path("benchmarks")


def compile_app(work, web):
    classes = work / ("web/WEB-INF/classes" if web else "classes")
    app = work / ("app.war" if web else "app.jar")
    sources = ["AutoParallelProbe", "BenchServlet", "ComputeBenchServlet"] if web else [
        "AutoParallelProbe", "CompilerLeafProbe", "AutoParallelBench"]
    sp.run(["javac", "--release", "17", "-cp", tomcat, "-d", classes,
            *((fixtures if name.endswith("Probe") else bench) / (name + ".java") for name in sources)], check=True)
    sp.run(["jar", "cf", app, "-C", work / "web", "."] if web else
           ["jar", "cfe", app, "AutoParallelBench", "-C", classes, "."], check=True)
    wasm = work / (app.name + ".wasm")
    sp.run([cli, "compile", "--java-version", "25", app, "-o", wasm],
           env=dict(os.environ, UNJW_TRACE_OPTIMIZATIONS="1"), check=True)
    print(f"{app.name} wasm_bytes={wasm.stat().st_size}", flush=True)
    return app, wasm


def commands(work, wasm, web):
    for name, cap in [("one", ["--max-cpus", "1"]), ("auto", [])]:
        args = [cli, "run", "--allow-dir", "", "--aot-cache-dir", work / "cache", *cap]
        if web:
            args += ["--listen", "127.0.0.1:0"]
        yield name, args + [wasm]


def measure_cli(work):
    app, wasm = compile_app(work, False)
    reference = None
    for name, args in [("jdk", [java, "-jar", app]), *commands(work, wasm, False)]:
        if name == "one":
            sp.run(args, stdout=sp.DEVNULL, check=True)
        stats = work / "stats"
        raw = sp.check_output(["/usr/bin/time", "-f", "%e %U %S %M", "-o", stats, *args], text=True)
        data = defaultdict(list)
        answers = []
        for line in raw.splitlines():
            key, ns, value = line.split()
            answers.append((key, value))
            data[key].append(int(ns) / 1e6)
        assert len(data) == 7 and all(len(v) == 40 for v in data.values())
        if reference is None:
            reference = answers
        assert answers == reference, name
        print(name, "wall_s user_s system_s peak_kib", stats.read_text().strip())
        for key, values in data.items():
            print(name, key, "first_ms median_ms p95_ms",
                  *(round(v, 5) for v in [values[0], median(values[20:]), sorted(values[20:])[18]]), flush=True)


def request(conn, path):
    before = time.perf_counter_ns()
    if path == "/io":
        conn.putrequest("POST", path)
        conn.putheader("Content-Length", "1")
        conn.endheaders()
        time.sleep(.005)
        conn.send(b"A")
    else:
        conn.request("GET", path)
    response = conn.getresponse()
    data = response.read()
    assert response.status == 200, (path, response.status, data)
    return data, (time.perf_counter_ns() - before) / 1e6


def load(port, clients, rounds, mode, expected):
    def begin():
        nonlocal start
        start = time.perf_counter()

    start = None
    barrier = Barrier(clients + 1, action=begin, timeout=90)

    def session(offset):
        conn = http.client.HTTPConnection("127.0.0.1", port, timeout=60)
        try:
            assert request(conn, "/ping")[0] == b"ok"
            samples = []
            barrier.wait()
            for i in range(rounds):
                index = i + offset
                if mode == "json":
                    path = "/json?n=500"
                elif mode == "ping" or (mode == "mixed" and index % 2 == 0):
                    path = "/ping"
                elif mode == "io" and index % 3 != 0:
                    path = "/ping" if index % 3 == 1 else "/io"
                else:
                    path = "/compute?n=" + str(3 + index % 4)
                answer, elapsed = request(conn, path)
                assert answer == expected[path], (path, answer)
                samples.append((path.split("?")[0], elapsed))
            return samples
        finally:
            conn.close()

    with ThreadPoolExecutor(max_workers=clients) as pool:
        jobs = [pool.submit(session, i) for i in range(clients)]
        barrier.wait()
        samples = [pair for job in jobs for pair in job.result()]
        seconds = time.perf_counter() - start
    return len(samples) / seconds, samples


def cpu_ticks(pid):
    fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return int(fields[11]) + int(fields[12])


def serve(work, name, args, expected, measure=True):
    log = work / (name+".log")
    with log.open("w") as stream:
        start = time.perf_counter()
        server = sp.Popen(args, stdout=stream, stderr=stream)
        try:
            while server.poll() is None and time.perf_counter() - start < 120:
                match = re.search(r"Serving HTTP on http://127.0.0.1:(\d+)", log.read_text())
                if match:
                    break
                time.sleep(.005)
            else:
                raise RuntimeError(log.read_text()[-2000:])
            port = int(match[1])
            conn = http.client.HTTPConnection("127.0.0.1", port, timeout=60)
            assert request(conn, "/ping")[0] == b"ok"
            print(name, "first_ping_ms", round((time.perf_counter()-start)*1000, 1), flush=True)
            if not measure:
                return
            for n in range(3, 7):
                path = "/compute?n=" + str(n)
                body = request(conn, path)[0]
                assert body == expected.setdefault(path, body)
            path = "/json?n=500"
            body = request(conn, path)[0]
            assert body == expected.setdefault(path, body)
            assert request(conn, "/io")[0] == b"ok"
            conn.close()
            load(port, 4, 12, "mixed", expected)
            for c in [1, 4, 16]:
                for position, mode in enumerate(["ping", "compute", "mixed", "io", "json", "ping"]):
                    trace_ping = (mode == "ping" and name != "tomcat"
                                  and "UNJW_TRACE_COMPUTE" in os.environ)
                    if trace_ping:
                        offset = log.stat().st_size
                    ticks = cpu_ticks(server.pid)
                    rates, timings = [], defaultdict(list)
                    for _ in range(2):
                        rate, samples = load(port, c, max(12, 128 // c), mode, expected)
                        rates.append(round(rate, 1))
                        for route, ms in samples:
                            timings[route].append(ms)
                    print(name, c, mode, "rps", *rates,
                          "cpu_s", round((cpu_ticks(server.pid) - ticks) / os.sysconf("SC_CLK_TCK"), 3),
                          "p99_ms", {key: round(sorted(v)[math.ceil(.99 * len(v)) - 1], 3)
                                     for key, v in timings.items()}, flush=True)
                    if trace_ping:
                        print(name, c, "after" if position else "before", "ping median_p99_us",
                              dispatch_phases(log, offset), flush=True)
                    status = Path(f"/proc/{server.pid}/status").read_text()
                    print(name, c, mode, "rss_kib",
                          dict(re.findall(r"^(RssAnon|RssFile|VmRSS):\s+(\d+)", status, re.M)))
            status = Path(f"/proc/{server.pid}/status").read_text()
            print(name, re.search(r"VmHWM:.*", status)[0], flush=True)
        except Exception:
            print(log.read_text()[-2000:])
            raise
        finally:
            server.terminate()
            try:
                server.wait(timeout=10)
            except sp.TimeoutExpired:
                server.kill()
                server.wait()


def measure_servlet(work):
    app, wasm = compile_app(work, True)
    sp.run(["javac", "--release", "17", "-cp", tomcat, "-d", work,
            bench / "BenchTomcatServer.java"], check=True)
    (work / "base/webapps").mkdir(parents=True)
    expected = {"/ping": b"ok", "/io": b"ok"}
    serve(work, "tomcat", [java, "-cp", f"{work}:{tomcat}:{annotations}",
          "BenchTomcatServer", work / "base", app], expected)
    for name, args in commands(work, wasm, True):
        if name == "one":
            serve(work, "cache", args, expected, False)
        serve(work, name, args, expected)


if __name__ == "__main__":
    with TemporaryDirectory() as directory:
        work = Path(directory)
        (work / "cache").mkdir(mode=0o700)
        measure_cli(work)
        measure_servlet(work)
