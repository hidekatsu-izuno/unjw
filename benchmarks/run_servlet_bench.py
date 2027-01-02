#!/usr/bin/env python3
"""Run Servlet HTTP performance comparison between unjw (debug) and OpenJDK 25 + Embedded Tomcat 11."""
import argparse
import json
from tempfile import TemporaryDirectory
import os
import re
import shutil
import signal
import socket
import statistics
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

BENCH_DIR = Path(__file__).resolve().parent
ROOT = BENCH_DIR.parent
RESULTS = ROOT / "target/benchmarks"
UNJW = ROOT / "target/debug/unjw"
TOMCAT_JAR = Path(os.getenv("MAVEN_REPO_LOCAL", Path.home() / ".m2/repository")) / "org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
ANNOTATIONS_JAR = Path(os.getenv("MAVEN_REPO_LOCAL", Path.home() / ".m2/repository")) / "jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"


def free_port():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def read_proc_rss_kib(pid):
    status_path = Path(f"/proc/{pid}/status")
    rss = 0
    hwm = 0
    if status_path.exists():
        for line in status_path.read_text().splitlines():
            if line.startswith("VmRSS:"):
                rss = int(line.split()[1])
            elif line.startswith("VmHWM:"):
                hwm = int(line.split()[1])
    return rss, hwm


def wait_for_server_ready(proc, port, timeout_s=30.0):
    """Wait until server answers GET /ping with 200 OK; return time from call start in ms."""
    t_start = time.perf_counter()
    deadline = t_start + timeout_s
    url = f"http://127.0.0.1:{port}/ping"
    while time.perf_counter() < deadline:
        if proc.poll() is not None:
            out, err = proc.communicate()
            raise RuntimeError(f"Server exited early rc={proc.returncode}\nstdout={out}\nstderr={err}")
        try:
            with urllib.request.urlopen(url, timeout=1.0) as resp:
                body = resp.read()
                if resp.status == 200 and body == b"OK\n":
                    return (time.perf_counter() - t_start) * 1000.0
        except Exception:
            time.sleep(0.005)
    proc.terminate()
    raise TimeoutError(f"Server on port {port} did not become ready within {timeout_s}s")


def stop_server(proc):
    if proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()


def run_http_bench(port, path, concurrency, reqs_per_worker, keep_alive=1, *, trace_client=False):
    cmd = [
        str(HTTP_BENCH),
        "127.0.0.1",
        str(port),
        path,
        str(concurrency),
        str(reqs_per_worker),
        str(keep_alive),
    ]
    if trace_client:
        cmd.append("--trace-client")
    p = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if p.returncode != 0:
        raise RuntimeError(f"http_bench failed: rc={p.returncode}\nstdout={p.stdout}\nstderr={p.stderr}")
    line = p.stdout.strip().splitlines()[-1]
    assert line.startswith("HTTP_BENCH "), f"Unexpected output: {line}"
    parsed = {}
    for token in line.split()[1:]:
        k, v = token.split("=", 1)
        if k == "path":
            parsed[k] = v
        elif k in ("c", "ka", "ok", "err", "reconn", "bytes"):
            parsed[k] = int(v)
        else:
            parsed[k] = float(v)
    if trace_client:
        parsed["client"] = [tuple(map(int, line.split()[1:])) for line in p.stdout.splitlines()
                            if line.startswith("CLIENT ")]
        assert len(parsed["client"]) == parsed["ok"]
    return parsed


def fetch_body(port, path):
    with urllib.request.urlopen(f"http://127.0.0.1:{port}{path}", timeout=5.0) as resp:
        return resp.status, resp.headers.get("Content-Type", ""), resp.read()


def measure_startup(name, make_cmd_and_port, runs=3):
    times = []
    rss_list = []
    for i in range(runs):
        cmd, port = make_cmd_and_port()
        t0 = time.perf_counter()
        proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        try:
            wait_for_server_ready(proc, port, timeout_s=60.0)
            elapsed_ms = (time.perf_counter() - t0) * 1000.0
            rss, hwm = read_proc_rss_kib(proc.pid)
            times.append(elapsed_ms)
            rss_list.append(rss)
        finally:
            stop_server(proc)
    res = {
        "samples_ms": [round(x, 2) for x in times],
        "median_ms": round(statistics.median(times), 2),
        "min_ms": round(min(times), 2),
        "max_ms": round(max(times), 2),
        "startup_rss_kib_median": int(statistics.median(rss_list)),
    }
    print(f"STARTUP {name}: {res}")
    return res


def run_server_suite(label, cmd, port):
    print(f"\n=== Servlet Benchmark Suite: {label} (port {port}) ===")
    t0 = time.perf_counter()
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    try:
        wait_for_server_ready(proc, port, timeout_s=60.0)
        startup_ms = (time.perf_counter() - t0) * 1000.0
        rss_init, hwm_init = read_proc_rss_kib(proc.pid)

        # 1. Verify response bodies across all endpoints (before warmup)
        bodies = {}
        for ep in ["/ping", "/json?n=20", "/compute?n=50000", "/static/sample.txt"]:
            status, ctype, body = fetch_body(port, ep)
            assert status == 200, f"{label} {ep} returned {status}"
            bodies[ep] = {"status": status, "len": len(body), "body": body}

        # 2. Warmup progression curve on /json?n=20 (c=1, keep-alive)
        # Send sequential batches from cold to steady state
        warmup_batches = [100, 400, 1000, 2000, 3000, 4000]
        warmup_curve = []
        cum = 0
        for batch_n in warmup_batches:
            r = run_http_bench(port, "/json?n=20", concurrency=1, reqs_per_worker=batch_n, keep_alive=1)
            cum += batch_n
            warmup_curve.append({
                "batch_reqs": batch_n,
                "cumulative_reqs": cum,
                "rps": r["rps"],
                "avg_us": r["avg_us"],
                "p50_us": r["p50_us"],
                "p95_us": r["p95_us"],
                "p99_us": r["p99_us"],
            })
            print(f"  WARMUP /json?n=20 cum={cum:5d}: rps={r['rps']:8.1f} p50={r['p50_us']:7.1f}us p99={r['p99_us']:7.1f}us")

        # 3. Full warmup across all endpoints (generous so OpenJDK C2 fully stabilizes on all paths)
        print("  Running additional warmup across all endpoints...")
        run_http_bench(port, "/ping", 4, 8000, 1)
        run_http_bench(port, "/json?n=20", 4, 6000, 1)
        run_http_bench(port, "/compute?n=50000", 4, 300, 1)
        run_http_bench(port, "/static/sample.txt", 4, 6000, 1)
        rss_warm, hwm_warm = read_proc_rss_kib(proc.pid)

        # 4. Steady-state measurements
        is_tomcat = "Tomcat" in label
        cases = [
            ("ping_c1_ka", "/ping", 1, 15000, 1),
            ("ping_c4_ka", "/ping", 4, 25000 if is_tomcat else 6000, 1),
            ("ping_c16_ka", "/ping", 16, 8000 if is_tomcat else 2000, 1),
            ("ping_c1_close", "/ping", 1, 2000, 0),
            ("json_c1_ka", "/json?n=20", 1, 8000, 1),
            ("json_c4_ka", "/json?n=20", 4, 20000 if is_tomcat else 3000, 1),
            ("json_c16_ka", "/json?n=20", 16, 6000 if is_tomcat else 1000, 1),
            ("compute_c1_ka", "/compute?n=50000", 1, 3000 if is_tomcat else 1000, 1),
            ("compute_c4_ka", "/compute?n=50000", 4, 5000 if is_tomcat else 400, 1),
            ("static_c1_ka", "/static/sample.txt", 1, 10000, 1),
            ("static_c4_ka", "/static/sample.txt", 4, 15000, 1),
            ("static_c16_ka", "/static/sample.txt", 16, 6000, 1),
        ]
        steady = {}
        for case_name, path, conc, reqs_pw, ka in cases:
            # Run 2 trials and keep the better/median or both for transparency
            t1 = run_http_bench(port, path, conc, reqs_pw, ka)
            t2 = run_http_bench(port, path, conc, reqs_pw, ka)
            # Pick trial with median (mean of 2) or store both and report average
            avg_rps = round((t1["rps"] + t2["rps"]) / 2.0, 1)
            avg_p50 = round((t1["p50_us"] + t2["p50_us"]) / 2.0, 1)
            avg_p95 = round((t1["p95_us"] + t2["p95_us"]) / 2.0, 1)
            avg_p99 = round((t1["p99_us"] + t2["p99_us"]) / 2.0, 1)
            avg_mean = round((t1["avg_us"] + t2["avg_us"]) / 2.0, 1)
            steady[case_name] = {
                "path": path,
                "concurrency": conc,
                "keep_alive": ka,
                "total_reqs_per_trial": conc * reqs_pw,
                "bytes": t1["bytes"],
                "rps": avg_rps,
                "avg_us": avg_mean,
                "p50_us": avg_p50,
                "p95_us": avg_p95,
                "p99_us": avg_p99,
                "trials": [t1, t2],
            }
            print(
                f"  STEADY {case_name:15s}: rps={avg_rps:8.1f} (t1={t1['rps']:.1f}, t2={t2['rps']:.1f}) "
                f"p50={avg_p50:7.1f}us p95={avg_p95:7.1f}us p99={avg_p99:7.1f}us reconn={t1['reconn']+t2['reconn']}"
            )

        rss_end, hwm_end = read_proc_rss_kib(proc.pid)
        return {
            "startup_ms": round(startup_ms, 2),
            "memory_kib": {
                "after_startup_rss": rss_init,
                "after_warmup_rss": rss_warm,
                "after_bench_rss": rss_end,
                "peak_hwm": hwm_end,
            },
            "warmup_curve": warmup_curve,
            "steady": steady,
            "bodies": {k: v["body"] for k, v in bodies.items()},
        }
    finally:
        stop_server(proc)


def trace_host_calls(cmd, port):
    # A single connection at a time keeps the host log in request order.
    paths = ["/ping", "/json?n=1", "/json?n=20", "/json?n=200",
             "/compute?n=1000", "/compute?n=50000", "/compute?n=500000"]
    log = WORK / "host-calls.log"
    with log.open("wb") as stream:
        proc = subprocess.Popen(cmd, stdout=stream, stderr=stream)
        try:
            wait_for_server_ready(proc, port)
            for path in paths * 3:  # two warm-up rounds for lazy class resolution
                status, _, body = fetch_body(port, path)
                assert status == 200 and body, (path, status)
        finally:
            stop_server(proc)
    lines = [line.split()[2:] for line in log.read_text().splitlines()
             if line.startswith("unjw host-calls ")]
    assert len(lines) == 3 * len(paths) + 1, log.read_text()
    report = {}
    for path, entries in zip(paths, lines[-len(paths):], strict=True):
        counts = {}
        for entry in entries:
            name, count = entry.rsplit("=", 1)
            counts[name] = counts.get(name, 0) + int(count)
        report[path] = counts
        print(path, sum(counts.values()), counts)
    (RESULTS / "servlet_host_calls.json").write_text(json.dumps(report, indent=2))


def trace_dispatch(cmd, port, clients=4):
    from servlet_phases import dispatch_phases

    measurements = {}
    log = WORK / "dispatch.log"
    with log.open("wb") as stream:
        proc = subprocess.Popen(cmd, stdout=stream, stderr=stream)
        try:
            wait_for_server_ready(proc, port)
            for path in ["/ping", "/json?n=20", "/compute?n=50000", "/static/sample.txt"]:
                offset = log.stat().st_size
                result = run_http_bench(port, path, clients, 2000 // clients)
                assert result["ok"] == 2000 and result["err"] == 0, result
                phases = dispatch_phases(log, offset)
                measurements[path] = phases
                print(path, "median_p99_us", phases)
        finally:
            stop_server(proc)
    name = "servlet_phases.json" if clients == 4 else f"servlet_phases_c{clients}.json"
    (RESULTS / name).write_text(json.dumps(measurements, indent=2))


def server_cpu_ticks(pid):
    # Process totals include all Java, I/O and compute threads, excluding
    # the separate load generator. comm can contain spaces or parentheses.
    if not sys.platform.startswith("linux"):
        return None
    fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return int(fields[11]), int(fields[12])


def server_cpu_seconds(pid):
    ticks = server_cpu_ticks(pid)
    return None if ticks is None else sum(ticks) / os.sysconf("SC_CLK_TCK")


def server_switches(pid):
    # The process status file only counts the thread group leader. Match
    # tasks by TID and start tick, excluding threads that start or disappear.
    counts = {}
    if sys.platform.startswith("linux"):
        for task in Path(f"/proc/{pid}/task").iterdir():
            try:
                start = (task / "stat").read_text().rsplit(")", 1)[1].split()[19]
                status = dict(line.split(":", 1) for line in (task / "status").read_text().splitlines())
                counts[task.name, start] = (int(status["voluntary_ctxt_switches"]),
                                            int(status["nonvoluntary_ctxt_switches"]),
                                            status["Name"].strip())
            except (FileNotFoundError, ProcessLookupError):
                continue
    return counts


def record_server_cost(trial, pid, before, switches, wall, total):
    if before is None:
        return
    ticks = server_cpu_ticks(pid)
    scale = 1e6 / (os.sysconf("SC_CLK_TCK") * total)
    user, system = ((end - start) * scale for end, start in zip(ticks, before))
    trial["server_user_us_per_request"] = user
    trial["server_system_us_per_request"] = system
    trial["server_cpu_us_per_request"] = user + system
    trial["server_cpus"] = (user + system) * total / (1e6 * wall)
    after = server_switches(pid)
    common = switches.keys() & after.keys()
    trial["server_unmatched_threads"] = len(switches.keys() ^ after.keys())
    # Report group totals by Linux thread name, combining numbered workers.
    # Only group on the final name. Renaming does not create another task.
    groups = {}
    for key in common:
        group = re.sub(r"[- ]?[0-9]+$", "", after[key][2])
        pair = groups.setdefault(group, [0, 0])
        for i in range(2):
            pair[i] += after[key][i] - switches[key][i]
    trial["server_switches_by_thread_name"] = groups
    for i, name in enumerate(("voluntary", "involuntary")):
        count = sum(pair[i] for pair in groups.values())
        trial[f"server_{name}_switches_per_request"] = count / total


def compare_dynamic(servers, result_name, matrix=False):
    """Match work per trial and rotate concurrency to reduce ordering effects."""
    paths = ("/ping", "/json?n=20", "/compute?n=50000")
    expected = {}
    results = {"profile": UNJW.parent.name, "servers": {name: [] for name, _ in servers}}
    if matrix:
        # Repeat both warmups in reverse order, restarting between conditions.
        # Both servers see identical schedules in each pair of processes.
        pairs = [(4, False), (16, True), (16, False), (4, True)]
        results["warmup_pairs"] = pairs
    else:
        results["requests_per_trial"] = 4800
        pairs = [(4, False)]
    for pair, (warm_clients, reverse) in enumerate(pairs):
        for name, make_command in (reversed(servers) if reverse else servers):
            cmd, port = make_command()
            records = []
            with (WORK / f"{name}.log").open("w") as log:
                proc = subprocess.Popen(cmd, stdout=log, stderr=log)
                try:
                    wait_for_server_ready(proc, port, timeout_s=60)
                    for path in paths:
                        status, _, body = fetch_body(port, path)
                        if status != 200 or body != expected.setdefault(path, body):
                            raise RuntimeError(f"Unexpected response from {name} on {path}")
                        warm = run_http_bench(port, path, warm_clients, 12000 // warm_clients)
                        if warm["ok"] != 12000 or warm["err"]:
                            raise RuntimeError(f"{name} warmup failed: {warm}")
                    if matrix:
                        # Each condition appears once at each position in a round.
                        cells = [(4, 4800), (16, 9600), (4, 9600), (16, 4800)]
                        if reverse:
                            cells.reverse()
                        schedule = [cells[i:] + cells[:i] for i in range(len(cells))]
                    else:
                        schedule = [[(c, 4800) for c in order]
                                    for order in ((1, 4, 16), (4, 16, 1), (16, 1, 4))]
                    for iteration, order in enumerate(schedule):
                        for clients, total in order:
                            for path in paths:
                                switches = server_switches(proc.pid)
                                before = server_cpu_ticks(proc.pid)
                                start = time.perf_counter()
                                trial = run_http_bench(port, path, clients, total // clients)
                                wall = time.perf_counter() - start
                                record_server_cost(trial, proc.pid, before, switches, wall, total)
                                if trial["ok"] != total or trial["err"] or trial["bytes"] != len(expected[path]):
                                    raise RuntimeError(f"{name} trial failed: {trial}")
                                if matrix:
                                    trial.update(pair=pair, warm_clients=warm_clients, total=total,
                                                 reverse=reverse, iteration=iteration)
                                records.append(trial)
                finally:
                    stop_server(proc)
            results["servers"][name].extend(records)
            if matrix:
                print(f"{name} pair={pair} warm_clients={warm_clients} trials={len(records)}", flush=True)
                continue
            for path in paths:
                for clients in (1, 4, 16):
                    rows = [r for r in records if r["path"] == path and r["c"] == clients]
                    metrics = " ".join(
                        f"{key}={statistics.median(r[key] for r in rows):.1f}"
                        for key in ("rps", "avg_us", "p50_us", "p95_us", "p99_us")
                    )
                    print(f"{name} {path} c={clients} {metrics}")
    (RESULTS / result_name).write_text(json.dumps(results, indent=2))


def main(dynamic=False, owner_control=False, diagnostic=None, result_name="servlet_dynamic.json", direct_control=False, matrix=False):
    assert UNJW.exists(), f"Missing {UNJW}"
    assert HTTP_BENCH.exists(), f"Missing {HTTP_BENCH}"
    assert TOMCAT_JAR.exists(), f"Missing {TOMCAT_JAR}"

    RESULTS.mkdir(parents=True, exist_ok=True)

    app_dir = WORK / "app"
    (app_dir / "WEB-INF/classes").mkdir(parents=True)
    (app_dir / "static").mkdir(parents=True)
    server_classes = WORK / "server"
    server_classes.mkdir()
    aot_dir = WORK / "aot_cache"
    aot_dir.mkdir(mode=0o700)

    # Compile BenchServlet and BenchTomcatServer
    subprocess.run(
        ["javac", "--release", "17", "-cp", str(TOMCAT_JAR), "-d", str(app_dir / "WEB-INF/classes"), str(BENCH_DIR / "BenchServlet.java")],
        check=True,
    )
    subprocess.run(
        ["javac", "--release", "17", "-cp", str(TOMCAT_JAR), "-d", str(server_classes), str(BENCH_DIR / "BenchTomcatServer.java")],
        check=True,
    )
    shutil.copy(BENCH_DIR / "web.xml", app_dir / "WEB-INF/web.xml")
    shutil.copy(BENCH_DIR / "sample.txt", app_dir / "static/sample.txt")

    war_path = WORK / "bench.war"
    subprocess.run(["jar", "cf", str(war_path), "-C", str(app_dir), "."], check=True)

    wasm_path = WORK / "bench.wasm"
    t0 = time.perf_counter()
    subprocess.run(
        [str(UNJW), "wasm", "--java-version", "17", str(war_path), "-o", str(wasm_path)],
        check=True,
    )
    wasm_compile_ms = (time.perf_counter() - t0) * 1000.0

    t0 = time.perf_counter()
    subprocess.run(
        [str(UNJW), "wasm", "--java-version", "17", "--with-aot-cache",
         "--aot-cache-dir", str(aot_dir), str(war_path), "-o", str(wasm_path)],
        check=True,
    )
    wasm_with_aot_cache_ms = (time.perf_counter() - t0) * 1000.0
    cwasm_files = list(aot_dir.glob("*.cwasm"))
    cwasm_bytes = cwasm_files[0].stat().st_size if cwasm_files else 0

    cp = f"{server_classes}:{TOMCAT_JAR}:{ANNOTATIONS_JAR}"

    # 1. Server startup benchmarks (3 runs each)
    def make_tomcat():
        p = free_port()
        td = WORK / f"tomcat_start_{p}"
        (td / "webapps").mkdir(parents=True, exist_ok=True)
        return ["java", "-cp", cp, "BenchTomcatServer", str(td), str(war_path), str(p)], p

    def make_unjw_no_aot():
        p = free_port()
        return [str(UNJW), "run", "--no-aot-cache", "--allow-dir", "", "--listen", f"127.0.0.1:{p}", str(wasm_path)], p

    def make_unjw_aot():
        p = free_port()
        return [str(UNJW), "run", "--aot-cache-dir", str(aot_dir), "--allow-dir", "", "--listen", f"127.0.0.1:{p}", str(wasm_path)], p

    if diagnostic is not None:
        diagnostic(*make_unjw_aot())
        return

    if "UNJW_TRACE_HOST_CALLS" in os.environ:
        trace_host_calls(*make_unjw_aot())
        return

    if "UNJW_TRACE_COMPUTE" in os.environ:
        # Keep trace I/O out of benchmark scores and avoid filling a stderr pipe.
        trace_dispatch(*make_unjw_aot())
        return

    if dynamic:
        servers = [("openjdk_tomcat", make_tomcat), ("unjw", make_unjw_aot)]
        def add_control(label, export):
            # Hide just one optional export without moving Wasm sections.
            marker = f"unjw-servlet-{export}-v1".encode()
            data = wasm_path.read_bytes()
            if data.count(marker) != 1:
                raise RuntimeError(f"Expected one {export} request export")
            control = WORK / f"{label}.wasm"
            control.write_bytes(data.replace(marker, marker[:-2] + b"xx"))
            # The control only exists as modified Wasm. Its first server startup
            # populates the runtime cache before the timed requests.

            def make_control():
                cmd, port = make_unjw_aot()
                cmd[-1] = str(control)
                return cmd, port

            servers.append((label, make_control))

        if owner_control:
            add_control("unjw_owner", "isolated")
        if direct_control:
            add_control("unjw_standard_entry", "direct")
        compare_dynamic(servers, result_name, matrix)
        return

    startup = {
        "openjdk_tomcat": measure_startup("OpenJDK 25 + Tomcat 11", make_tomcat, runs=3),
        "unjw_no_aot": measure_startup("unjw (no AOT cache)", make_unjw_no_aot, runs=3),
        "unjw_aot_warm": measure_startup("unjw (AOT cached)", make_unjw_aot, runs=3),
    }

    # 2. Full warmup + steady-state suite on OpenJDK + Tomcat
    p_tc = free_port()
    tc_base = WORK / "tomcat_bench"
    (tc_base / "webapps").mkdir(parents=True)
    tc_cmd = ["java", "-cp", cp, "BenchTomcatServer", str(tc_base), str(war_path), str(p_tc)]
    tc_res = run_server_suite("OpenJDK 25 + Tomcat 11", tc_cmd, p_tc)

    # 3. Full warmup + steady-state suite on unjw (debug, AOT cached)
    p_uj = free_port()
    uj_cmd = [str(UNJW), "run", "--aot-cache-dir", str(aot_dir), "--allow-dir", "", "--listen", f"127.0.0.1:{p_uj}", str(wasm_path)]
    uj_res = run_server_suite("unjw (debug, AOT cached)", uj_cmd, p_uj)

    # 4. Verify response bodies match byte-for-byte
    for ep in tc_res["bodies"]:
        assert tc_res["bodies"][ep] == uj_res["bodies"][ep], (
            f"Body mismatch on {ep}: tomcat={tc_res['bodies'][ep][:100]!r} vs unjw={uj_res['bodies'][ep][:100]!r}"
        )
    print("\nVerified byte-for-byte identical responses across all 4 endpoints!")

    del tc_res["bodies"]
    del uj_res["bodies"]

    results = {
        "build": {
            "war_bytes": war_path.stat().st_size,
            "wasm_bytes": wasm_path.stat().st_size,
            "cwasm_bytes": cwasm_bytes,
            "wasm_compile_ms": round(wasm_compile_ms, 2),
            "wasm_with_aot_cache_ms": round(wasm_with_aot_cache_ms, 2),
        },
        "startup": startup,
        "openjdk_tomcat": tc_res,
        "unjw": uj_res,
    }

    out_path = RESULTS / "servlet_results.json"
    results["profile"] = UNJW.parent.name
    out_path.write_text(json.dumps(results, indent=2))
    print(f"Saved Servlet results to {out_path}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--trace-clients", type=int, choices=(1, 4, 16), help="concurrency for UNJW_TRACE_COMPUTE")
    parser.add_argument("--dynamic", action="store_true", help="compare equal dynamic request counts")
    parser.add_argument("--matrix", action="store_true", help="vary warmup concurrency, request count and server order")
    parser.add_argument("--owner-control", action="store_true", help="also measure the same Wasm without request isolation")
    parser.add_argument("--direct-control", action="store_true", help="also measure the same Wasm without initial request metadata")
    parser.add_argument("--result-name", help="JSON filename in target/benchmarks for a separate dynamic experiment")
    args = parser.parse_args()
    if args.trace_clients and "UNJW_TRACE_COMPUTE" not in os.environ:
        parser.error("--trace-clients requires UNJW_TRACE_COMPUTE")
    if args.result_name is not None and (not args.dynamic or not re.fullmatch(r"[a-zA-Z0-9_-]+[.]json", args.result_name)):
        parser.error("--result-name requires --dynamic and a simple .json filename")
    if args.matrix and not args.dynamic:
        parser.error("--matrix requires --dynamic")
    if args.direct_control and not args.dynamic:
        parser.error("--direct-control requires --dynamic")
    if args.owner_control and not args.dynamic:
        parser.error("--owner-control requires --dynamic")
    if "UNJW_TRACE_HOST_CALLS" in os.environ and (args.dynamic or "UNJW_TRACE_COMPUTE" in os.environ):
        parser.error("run UNJW_TRACE_HOST_CALLS separately from timing experiments")
    if args.dynamic and "UNJW_TRACE_COMPUTE" in os.environ:
        parser.error("unset UNJW_TRACE_COMPUTE for --dynamic")
    with TemporaryDirectory() as directory:
        WORK = Path(directory)
        HTTP_BENCH = WORK / "http_bench"
        subprocess.run(["gcc", "-O2", "-pthread", BENCH_DIR / "http_bench.c", "-o", HTTP_BENCH], check=True)
        diagnostic = None
        if args.trace_clients:
            from functools import partial
            diagnostic = partial(trace_dispatch, clients=args.trace_clients)
        main(args.dynamic, args.owner_control, diagnostic, args.result_name or
             ("servlet_matrix.json" if args.matrix else "servlet_dynamic.json"), args.direct_control, args.matrix)
