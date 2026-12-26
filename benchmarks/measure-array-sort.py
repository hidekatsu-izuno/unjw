"""Run through tools/low-load. Compare the same Wasm with one CPU and automatic scheduling."""
from collections import Counter, defaultdict
import os
from pathlib import Path
import re
from statistics import median
import subprocess as sp
from tempfile import TemporaryDirectory

os.chdir(Path(__file__).resolve().parents[1])
cli = "target/debug/unjw"
rounds = 12


def collect(command, trace=False):
    result = sp.run([*command, str(rounds)], check=True, text=True,
                    env=dict(os.environ, UNJW_TRACE_COMPUTE="1") if trace else None,
                    stdout=sp.PIPE, stderr=sp.PIPE if trace else None)
    rows = [row.split() for row in result.stdout.splitlines()]
    assert len(rows) == rounds * 6 * 3
    hashes = [(t, n, api, h) for t, n, api, _, h in rows]
    if not trace:
        return hashes
    lanes = re.findall(r"unjw compute sort lanes=(\d+) ", result.stderr)
    assert len(lanes) == len(rows), (len(lanes), len(rows), result.stderr[-500:])
    samples = defaultdict(list)
    for (t, n, _, elapsed, _), lane in zip(rows, lanes):
        samples[n, t].append((int(elapsed) / 1e6, int(lane)))
    return hashes, samples


with TemporaryDirectory() as temp:
    work = Path(temp)
    jar, wasm = work / "app.jar", work / "app.wasm"
    sp.run(["javac", "--release", "21", "-d", work, "benchmarks/ArraySortBench.java"], check=True)
    sp.run(["jar", "cfe", jar, "ArraySortBench", "-C", work, "ArraySortBench.class"], check=True)
    expected = collect(["java", "-XX:ActiveProcessorCount=4", "-jar", jar])
    sp.run([cli, "wasm", "--java-version", "21", jar, "-o", wasm], check=True)
    run = [cli, "run", "--allow-dir", "", "--aot-cache-dir", work / "cache"]
    one, serial = collect([*run, "--max-cpus", "1", wasm, "--"], True)
    assert one == expected and all(lane == 1 for rows in serial.values() for _, lane in rows)
    auto, timed = collect([*run, wasm, "--"], True)
    assert auto == expected
    print("elements type one_ms auto_ms speedup auto_lanes_counts")
    for key, values in timed.items():
        # Discard initial tuning samples. Report actual decisions including serial fallback.
        a = median(ms for ms, _ in serial[key][6:])
        b = median(ms for ms, _ in values[6:])
        print(*key, round(a, 2), round(b, 2), round(a/b, 2), dict(Counter(x for _, x in values[6:])))
