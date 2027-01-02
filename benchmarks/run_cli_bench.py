#!/usr/bin/env python3
"""Run CLI performance comparison between unjw (debug) and OpenJDK 25."""
import json
from tempfile import TemporaryDirectory
import os
import statistics
import subprocess
import sys
import time
from pathlib import Path

BENCH_DIR = Path(__file__).resolve().parent
ROOT = BENCH_DIR.parent
RESULTS = ROOT / "target/benchmarks"
UNJW = ROOT / "target/debug/unjw"
WORKLOADS = (
    "sieve", "matmul", "gc_tree", "collections", "string_regex", "sha256",
    "graph_bfs", "iterator_orders", "unicode_utf8", "dispatch", "decimal_invoice",
)


def run_timed(cmd, env=None):
    """Run command, returning (elapsed_ms, maxrss_kib, stdout, stderr, returncode)."""
    t0 = time.perf_counter()
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
    stdout_b, stderr_b = p.communicate()
    # We can't easily isolate single-child rusage via getrusage(RUSAGE_CHILDREN) because it's cumulative.
    # Use /usr/bin/time when we want per-process maxrss.
    elapsed_ms = (time.perf_counter() - t0) * 1000.0
    return elapsed_ms, stdout_b.decode("utf-8", "replace"), stderr_b.decode("utf-8", "replace"), p.returncode


def run_with_rss(cmd, env=None):
    """Run command via /usr/bin/time to capture exact per-process MaxRSS (KiB) and wall time."""
    rss_file = WORK / "last_rss.txt"
    full_cmd = ["/usr/bin/time", "-f", "%M", "-o", str(rss_file)] + list(cmd)
    t0 = time.perf_counter()
    p = subprocess.run(full_cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
    elapsed_ms = (time.perf_counter() - t0) * 1000.0
    maxrss_kib = int(rss_file.read_text().strip()) if rss_file.exists() else 0
    return (
        elapsed_ms,
        maxrss_kib,
        p.stdout.decode("utf-8", "replace"),
        p.stderr.decode("utf-8", "replace"),
        p.returncode,
    )


def stats(values):
    s = sorted(values)
    n = len(s)
    p95_idx = min(n - 1, int(round(0.95 * (n - 1))))
    return {
        "count": n,
        "min": round(s[0], 3),
        "median": round(statistics.median(s), 3),
        "mean": round(statistics.mean(s), 3),
        "p95": round(s[p95_idx], 3),
        "max": round(s[-1], 3),
        "samples": [round(x, 3) for x in values],
    }


def parse_bench_output(stdout):
    rows = {}
    for line in stdout.splitlines():
        if not line.startswith("RESULT\t"):
            continue
        _, name, phase, idx, ms, checksum = line.split("\t")
        rows.setdefault(name, {"warmup": [], "measure": [], "checksum": int(checksum)})
        assert rows[name]["checksum"] == int(checksum), f"Unstable checksum for {name}"
        rows[name][phase].append(float(ms))
    return rows


def main():
    assert UNJW.exists(), f"Missing {UNJW}"
    RESULTS.mkdir(parents=True, exist_ok=True)
    aot_dir = WORK / "aot_cache"
    aot_dir.mkdir(mode=0o700)

    results = {"build": {}, "startup_hello": {}, "cli_bench": {}}

    # 1. Build Hello.jar & hello.wasm
    hello_classes = WORK / "hello_classes"
    hello_classes.mkdir()
    subprocess.run(
        ["javac", "--release", "17", "-d", str(hello_classes), str(BENCH_DIR / "Hello.java")],
        check=True,
    )
    hello_jar = WORK / "hello.jar"
    subprocess.run(
        ["jar", "--create", "--file", str(hello_jar), "--main-class", "Hello", "-C", str(hello_classes), "."],
        check=True,
    )
    hello_wasm = WORK / "hello.wasm"
    t_wasm, rss_wasm, _, err, rc = run_with_rss(
        [str(UNJW), "wasm", "--java-version", "17", str(hello_jar), "-o", str(hello_wasm)]
    )
    assert rc == 0, err

    # 2. Build clibench.jar & clibench.wasm
    cb_classes = WORK / "cb_classes"
    cb_classes.mkdir()
    subprocess.run(
        ["javac", "-encoding", "UTF-8", "--release", "17", "-d", str(cb_classes), str(BENCH_DIR / "CliBench.java")],
        check=True,
    )
    cb_jar = WORK / "clibench.jar"
    subprocess.run(
        ["jar", "--create", "--file", str(cb_jar), "--main-class", "CliBench", "-C", str(cb_classes), "."],
        check=True,
    )
    cb_wasm = WORK / "clibench.wasm"
    t_cb_wasm, rss_cb_wasm, _, err, rc = run_with_rss(
        [str(UNJW), "wasm", "--java-version", "17", str(cb_jar), "-o", str(cb_wasm)]
    )
    assert rc == 0, err

    # Time the entire archive-to-Wasm conversion including cache creation.
    t_cb_aot, rss_cb_aot, _, err, rc = run_with_rss(
        [str(UNJW), "wasm", "--java-version", "17", "--with-aot-cache",
         "--aot-cache-dir", str(aot_dir), str(cb_jar), "-o", str(cb_wasm)]
    )
    assert rc == 0, err
    cb_cwasm_files = list(aot_dir.glob("*.cwasm"))
    cb_cwasm_size = cb_cwasm_files[0].stat().st_size if cb_cwasm_files else 0

    results["build"] = {
        "hello_jar_bytes": hello_jar.stat().st_size,
        "hello_wasm_bytes": hello_wasm.stat().st_size,
        "hello_wasm_compile_ms": round(t_wasm, 2),
        "clibench_jar_bytes": cb_jar.stat().st_size,
        "clibench_wasm_bytes": cb_wasm.stat().st_size,
        "clibench_cwasm_bytes": cb_cwasm_size,
        "clibench_wasm_compile_ms": round(t_cb_wasm, 2),
        "clibench_wasm_with_aot_cache_ms": round(t_cb_aot, 2),
    }
    print("BUILD:", json.dumps(results["build"]))

    # 3. Startup benchmark: Hello
    # 3a. OpenJDK 25
    java_times = []
    java_rss = []
    for i in range(12):  # 2 warmup + 10 measured
        ms, rss, out, err, rc = run_with_rss(["java", "-jar", str(hello_jar), "unjw"])
        assert rc == 0 and out.strip() == "Hello, unjw!", f"rc={rc} out={out!r} err={err!r}"
        if i == 0:
            results["startup_hello"]["openjdk_cold_first_ms"] = round(ms, 3)
        if i >= 2:
            java_times.append(ms)
            java_rss.append(rss)
    results["startup_hello"]["openjdk_warm_os"] = {**stats(java_times), "maxrss_kib_median": int(statistics.median(java_rss))}
    print("HELLO OpenJDK:", results["startup_hello"]["openjdk_warm_os"])

    # 3b. unjw --no-aot-cache hello.wasm (Cranelift JIT every run)
    unjw_jit_times = []
    unjw_jit_rss = []
    for i in range(7):  # 2 warmup + 5 measured
        ms, rss, out, err, rc = run_with_rss(
            [str(UNJW), "run", "--no-aot-cache", "--allow-dir", "", str(hello_wasm), "--", "unjw"]
        )
        assert rc == 0 and out.strip() == "Hello, unjw!", f"rc={rc} out={out!r} err={err!r}"
        if i >= 2:
            unjw_jit_times.append(ms)
            unjw_jit_rss.append(rss)
    results["startup_hello"]["unjw_wasm_no_aot"] = {**stats(unjw_jit_times), "maxrss_kib_median": int(statistics.median(unjw_jit_rss))}
    print("HELLO unjw (no AOT):", results["startup_hello"]["unjw_wasm_no_aot"])

    # 3c. unjw with AOT cache (1st run populates cache, then 2 warmup + 10 measured)
    hello_aot_dir = WORK / "hello_aot"
    hello_aot_dir.mkdir(mode=0o700)
    ms_cold_aot, rss_cold_aot, out, err, rc = run_with_rss(
        [str(UNJW), "run", "--aot-cache-dir", str(hello_aot_dir), "--allow-dir", "", str(hello_wasm), "--", "unjw"]
    )
    assert rc == 0 and out.strip() == "Hello, unjw!", f"rc={rc} out={out!r} err={err!r}"
    hello_cwasm_files = list(hello_aot_dir.glob("*.cwasm"))
    assert len(hello_cwasm_files) == 1, f"Expected 1 cwasm in {hello_aot_dir}, got {hello_cwasm_files}"
    results["build"]["hello_cwasm_bytes"] = hello_cwasm_files[0].stat().st_size
    results["startup_hello"]["unjw_wasm_aot_populate_ms"] = round(ms_cold_aot, 3)

    unjw_aot_times = []
    unjw_aot_rss = []
    for i in range(12):  # 2 warmup + 10 measured
        ms, rss, out, err, rc = run_with_rss(
            [str(UNJW), "run", "--aot-cache-dir", str(hello_aot_dir), "--allow-dir", "", str(hello_wasm), "--", "unjw"]
        )
        assert rc == 0 and out.strip() == "Hello, unjw!", f"rc={rc} out={out!r} err={err!r}"
        if i >= 2:
            unjw_aot_times.append(ms)
            unjw_aot_rss.append(rss)
    results["startup_hello"]["unjw_wasm_aot_warm"] = {**stats(unjw_aot_times), "maxrss_kib_median": int(statistics.median(unjw_aot_rss))}
    print("HELLO unjw (AOT warm):", results["startup_hello"]["unjw_wasm_aot_warm"])

    # 3d. unjw run hello.jar directly (JAR -> Wasm + AOT cache hit)
    unjw_jar_times = []
    unjw_jar_rss = []
    for i in range(7):  # 2 warmup + 5 measured
        ms, rss, out, err, rc = run_with_rss(
            [str(UNJW), "run", "--java-version", "17", "--aot-cache-dir", str(hello_aot_dir), "--allow-dir", "", str(hello_jar), "--", "unjw"]
        )
        assert rc == 0 and out.strip() == "Hello, unjw!", f"rc={rc} out={out!r} err={err!r}"
        if i >= 2:
            unjw_jar_times.append(ms)
            unjw_jar_rss.append(rss)
    results["startup_hello"]["unjw_jar_aot_warm"] = {**stats(unjw_jar_times), "maxrss_kib_median": int(statistics.median(unjw_jar_rss))}
    print("HELLO unjw (JAR+AOT):", results["startup_hello"]["unjw_jar_aot_warm"])

    # 4. In-process CLI benchmark suite (warmup=20, iters=20 so OpenJDK C2 fully stabilizes)
    print("\n--- Running CliBench on OpenJDK 25 ---")
    java_total_ms, java_cb_rss, java_out, java_err, rc = run_with_rss(
        ["java", "-jar", str(cb_jar), "--warmup", "20", "--iters", "20"]
    )
    assert rc == 0, java_err
    java_parsed = parse_bench_output(java_out)

    print("--- Running CliBench on unjw (debug, AOT cached) ---")
    unjw_total_ms, unjw_cb_rss, unjw_out, unjw_err, rc = run_with_rss(
        [str(UNJW), "run", "--aot-cache-dir", str(aot_dir), "--allow-dir", "", str(cb_wasm), "--", "--warmup", "20", "--iters", "20"]
    )
    assert rc == 0, unjw_err
    unjw_parsed = parse_bench_output(unjw_out)

    # Verify checksums match identically
    for runtime, parsed in (("OpenJDK", java_parsed), ("unjw", unjw_parsed)):
        if tuple(parsed) != WORKLOADS:
            raise ValueError(f"Unexpected workloads from {runtime}: {tuple(parsed)}")
    assert all(len(row[phase]) == 20 for parsed in (java_parsed, unjw_parsed)
               for row in parsed.values() for phase in ("warmup", "measure"))
    workloads = {}
    for name in java_parsed:
        assert name in unjw_parsed, f"Missing workload {name} in unjw output"
        assert java_parsed[name]["checksum"] == unjw_parsed[name]["checksum"], (
            f"Checksum mismatch for {name}: java={java_parsed[name]['checksum']} vs unjw={unjw_parsed[name]['checksum']}"
        )
        j_w = java_parsed[name]["warmup"]
        j_m = java_parsed[name]["measure"]
        u_w = unjw_parsed[name]["warmup"]
        u_m = unjw_parsed[name]["measure"]
        j_med = statistics.median(j_m)
        u_med = statistics.median(u_m)
        workloads[name] = {
            "checksum": java_parsed[name]["checksum"],
            "openjdk_warmup_ms": [round(x, 3) for x in j_w],
            "openjdk_steady": stats(j_m),
            "unjw_warmup_ms": [round(x, 3) for x in u_w],
            "unjw_steady": stats(u_m),
            "ratio_unjw_over_openjdk_steady": round(u_med / j_med, 3),
            "ratio_unjw_over_openjdk_iter1": round(u_w[0] / j_w[0], 3),
        }
        print(
            f"WORKLOAD {name:14s} | Iter1: OpenJDK={j_w[0]:7.2f}ms unjw={u_w[0]:7.2f}ms ({u_w[0]/j_w[0]:.2f}x) "
            f"| Steady med: OpenJDK={j_med:7.2f}ms unjw={u_med:7.2f}ms ({u_med/j_med:.2f}x)"
        )

    results["cli_bench"] = {
        "openjdk_total_ms": round(java_total_ms, 2),
        "openjdk_maxrss_kib": java_cb_rss,
        "unjw_total_ms": round(unjw_total_ms, 2),
        "unjw_maxrss_kib": unjw_cb_rss,
        "workloads": workloads,
    }

    out_path = RESULTS / "cli_results.json"
    results["profile"] = UNJW.parent.name
    out_path.write_text(json.dumps(results, indent=2))
    print(f"\nSaved CLI results to {out_path}")


if __name__ == "__main__":
    with TemporaryDirectory() as directory:
        WORK = Path(directory)
        main()
