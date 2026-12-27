"""Sample CPU usage of the local development server on Linux x86-64."""
import collections
import os
from pathlib import Path
import platform
import struct
import subprocess
import tempfile

import run_servlet_bench as bench


def profile(cmd, port):
    samples = bench.WORK / "samples"
    lib = bench.WORK / "sample.so"
    subprocess.run(["gcc", "-shared", "-fPIC", "-O2", Path(__file__).with_name("servlet_samples.c"), "-o", lib], check=True)
    env = dict(os.environ, LD_PRELOAD=str(lib), UNJW_SAMPLE_FILE=str(samples))
    env.pop("UNJW_TRACE_COMPUTE", None)
    proc = subprocess.Popen(cmd, env=env)
    traces = {}
    regions = {}
    try:
        bench.wait_for_server_ready(proc, port)
        for path in ["/ping", "/json?n=20", "/compute?n=50000"]:
            bench.run_http_bench(port, path, 16, 200)
            offset = samples.stat().st_size
            result = bench.run_http_bench(port, path, 16, 2000)
            assert result["ok"] == 32000 and result["err"] == 0
            traces[path] = [pc for pc, in struct.iter_unpack("Q", samples.read_bytes()[offset:])]
            for line in Path(f"/proc/{proc.pid}/maps").read_text().splitlines():
                bounds, flags, off, _, _, *file = line.split(maxsplit=5)
                if "x" in flags:
                    start, end = (int(addr, 16) for addr in bounds.split("-"))
                    regions[start, end] = file[0] if file else "<anonymous executable>"
                if file == [str(bench.UNJW)] and int(off, 16) == 0:
                    base = int(bounds.split("-")[0], 16)
    finally:
        bench.stop_server(proc)
    symbols = {}
    for pc in set().union(*traces.values()):
        image = next((file for (start, end), file in regions.items() if start <= pc < end), "<unmapped>")
        if image != str(bench.UNJW):
            symbols[pc] = Path(image).name
    pcs = sorted(set().union(*traces.values()).difference(symbols))
    names = subprocess.run(["addr2line", "-f", "-C", "-e", bench.UNJW],
                           input="".join(f"{pc-base:x}\n" for pc in pcs), text=True, capture_output=True, check=True)
    symbols.update(zip(pcs, names.stdout.splitlines()[::2], strict=True))
    for path, trace in traces.items():
        print(path, len(trace))
        for name, n in collections.Counter(symbols[pc] for pc in trace).most_common(24):
            print(f"{100*n/len(trace):5.1f}% {name[:125]}")


if __name__ == "__main__":
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        raise SystemExit("The sampling helper requires Linux x86-64")
    with tempfile.TemporaryDirectory() as directory:
        bench.WORK = Path(directory)
        bench.HTTP_BENCH = bench.WORK / "http_bench"
        subprocess.run(["gcc", "-O2", "-pthread", bench.BENCH_DIR / "http_bench.c", "-o", bench.HTTP_BENCH], check=True)
        bench.main(diagnostic=profile)
