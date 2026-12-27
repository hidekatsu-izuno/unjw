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
    workers = {}
    try:
        bench.wait_for_server_ready(proc, port)
        for path in ["/ping", "/json?n=20", "/compute?n=50000"]:
            bench.run_http_bench(port, path, 16, 200)
            offset = samples.stat().st_size
            result = bench.run_http_bench(port, path, 16, 2000)
            assert result["ok"] == 32000 and result["err"] == 0
            traces[path] = list(struct.iter_unpack("QQ", samples.read_bytes()[offset:]))
            for task in Path(f"/proc/{proc.pid}/task").iterdir():
                try:
                    workers[int(task.name)] = (task / "comm").read_text().strip()
                except FileNotFoundError:
                    pass
            for line in Path(f"/proc/{proc.pid}/maps").read_text().splitlines():
                bounds, flags, off, _, _, *file = line.split(maxsplit=5)
                if "x" in flags:
                    start, end = (int(addr, 16) for addr in bounds.split("-"))
                    regions[start, end] = (file[0] if file else "<anonymous executable>", int(off, 16))
                if file == [str(bench.UNJW)] and int(off, 16) == 0:
                    base = int(bounds.split("-")[0], 16)
    finally:
        bench.stop_server(proc)
    symbols = {}
    addresses = {pc for trace in traces.values() for pc, _ in trace}
    libc = {}
    for pc in addresses:
        for (start, end), (image, offset) in regions.items():
            if start <= pc < end:
                if image == str(bench.UNJW):
                    break
                if image.endswith("/libc.so.6"):
                    # The kernel often charges samples to the return PC of a
                    # blocking syscall. Keep those separate from user code.
                    if image not in libc:
                        libc[image] = Path(image).read_bytes()
                    pos = pc - start + offset
                    if libc[image][pos-2:pos] == b"\x0f\x05":
                        symbols[pc] = f"libc syscall return +0x{pos:x}"
                    else:
                        symbols[pc] = f"libc user page +0x{pos & ~4095:x}"
                else:
                    symbols[pc] = Path(image).name
                break
        else:
            symbols[pc] = "<unmapped>"
    pcs = sorted(addresses.difference(symbols))
    names = subprocess.run(["addr2line", "-f", "-C", "-e", bench.UNJW],
                           input="".join(f"{pc-base:x}\n" for pc in pcs), text=True, capture_output=True, check=True)
    symbols.update(zip(pcs, names.stdout.splitlines()[::2], strict=True))
    for path, trace in traces.items():
        print(path, len(trace))
        by_thread = collections.Counter(tid for _, tid in trace)
        for tid, count in by_thread.most_common(10):
            print(f"  tid={tid} {workers.get(tid, '?')} samples={count}")
        for name, n in collections.Counter(symbols[pc] for pc, _ in trace).most_common(24):
            print(f"{100*n/len(trace):5.1f}% {name[:125]}")


if __name__ == "__main__":
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        raise SystemExit("The sampling helper requires Linux x86-64")
    with tempfile.TemporaryDirectory() as directory:
        bench.WORK = Path(directory)
        bench.HTTP_BENCH = bench.WORK / "http_bench"
        subprocess.run(["gcc", "-O2", "-pthread", bench.BENCH_DIR / "http_bench.c", "-o", bench.HTTP_BENCH], check=True)
        bench.main(diagnostic=profile)
