"""Compare connection driver counts with Java requests pinned to the owner."""
import json
from pathlib import Path
import statistics
import subprocess
import tempfile

import run_servlet_bench as bench


def measure(command, port):
    # Suppress independent request handoff for every CPU cap. The handlers
    # below do not use parallel array kernels or suspended computations.
    source = Path(command[-1]).read_bytes()
    marker = b"unjw-servlet-isolated-v1"
    assert source.count(marker) == 1
    control = bench.WORK / "owner.wasm"
    control.write_bytes(source.replace(marker, b"unjw-servlet-isolated-xx"))
    paths = ["/ping", "/json?n=20", "/static/sample.txt"]
    results = []
    expected = {}
    for limit in (4, 1, 2):
        cmd = [*command[:-1], "--max-cpus", str(limit), str(control)]
        with (bench.WORK / f"owner-{limit}.log").open("w") as log:
            proc = subprocess.Popen(cmd, stdout=log, stderr=log)
            try:
                bench.wait_for_server_ready(proc, port, timeout_s=60)
                for path in paths:
                    status, _, body = bench.fetch_body(port, path)
                    assert status == 200 and body == expected.setdefault(path, body)
                    warm = bench.run_http_bench(port, path, 4, 1000)
                    assert warm["ok"] == 4000 and not warm["err"]
                for order in ((4, 16), (16, 4), (4, 16)):
                    for clients in order:
                        for path in paths:
                            before = bench.server_cpu_seconds(proc.pid)
                            row = bench.run_http_bench(port, path, clients, 4800 // clients)
                            assert row["ok"] == 4800 and not row["err"]
                            assert row["bytes"] == len(expected[path])
                            if before is not None:
                                cpu = bench.server_cpu_seconds(proc.pid) - before
                                row["cpu_us"] = cpu * 1e6 / 4800
                            results.append(dict(row, limit=limit))
            finally:
                bench.stop_server(proc)
        for path in paths:
            for clients in (4, 16):
                rows = [r for r in results if r["limit"] == limit
                        and r["path"] == path and r["c"] == clients]
                stats = {key: round(statistics.median(r[key] for r in rows), 1)
                         for key in ("rps", "p99_us", "cpu_us") if key in rows[0]}
                print(limit, path, clients, stats, flush=True)
    (bench.RESULTS / "servlet_drivers.json").write_text(json.dumps(results, indent=2))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        bench.WORK = Path(directory)
        bench.HTTP_BENCH = bench.WORK / "http_bench"
        subprocess.run(["gcc", "-O2", "-pthread", bench.BENCH_DIR / "http_bench.c",
                        "-o", bench.HTTP_BENCH], check=True)
        bench.main(diagnostic=measure)
