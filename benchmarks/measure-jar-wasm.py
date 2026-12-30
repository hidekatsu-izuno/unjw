"""Time unjw wasm on immutable JARs and check for reproducible output."""

import argparse
import hashlib
from pathlib import Path
from statistics import median
import subprocess
import tempfile
from time import perf_counter_ns


def measure(jar, output):
    times = []
    digest = None
    for _ in range(6):
        start = perf_counter_ns()
        subprocess.run(
            ["target/debug/unjw", "wasm", "--java-version", "25", jar, "-o", output],
            check=True,
        )
        times.append((perf_counter_ns() - start) / 1e6)
        current = hashlib.sha256(output.read_bytes()).hexdigest()
        if digest is not None and digest != current:
            raise RuntimeError(f"{jar}: Wasm output changed between runs")
        digest = current
    samples = times[1:]
    print(
        f"{jar}  median {median(samples):.1f} ms  "
        f"range {min(samples):.1f}–{max(samples):.1f} ms  sha256 {digest}",
        flush=True,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("jars", nargs="+", type=Path)
    with tempfile.TemporaryDirectory() as work:
        for jar in parser.parse_args().jars:
            measure(jar, Path(work) / "app.wasm")
