"""Repeat a single CliBench workload with rotated process order."""
import argparse
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from run_cli_bench import BENCH_DIR, UNJW, RESULTS, WORKLOADS, parse_bench_output, stats


def positive(value):
    count = int(value)
    if count <= 0:
        raise argparse.ArgumentTypeError("expected a positive integer")
    return count


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("workload", choices=WORKLOADS)
    parser.add_argument("--iters", type=positive, default=100)
    parser.add_argument("--rounds", type=positive, default=3)
    parser.add_argument("--baseline-wasm", type=Path,
                        help="previously compiled CliBench module compatible with this CLI")
    args = parser.parse_args()
    RESULTS.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory() as directory:
        work = Path(directory)
        classes = work / "classes"
        classes.mkdir()
        jar = work / "cli.jar"
        wasm = work / "cli.wasm"
        cache = work / "cache"
        cache.mkdir(mode=0o700)
        subprocess.run(["javac", "-encoding", "UTF-8", "--release", "17", "-d", classes, BENCH_DIR / "CliBench.java"],
                       check=True)
        subprocess.run(["jar", "cfe", jar, "CliBench", "-C", classes, "."], check=True)
        subprocess.run([UNJW, "wasm", "--java-version", "17", "--with-aot-cache",
                        "--aot-cache-dir", cache, jar, "-o", wasm], check=True)
        run = [UNJW, "run", "--allow-dir", "", "--aot-cache-dir", cache]
        commands = {"openjdk": ["java", "-jar", jar], "unjw": run + [wasm, "--"]}
        if args.baseline_wasm:
            commands["baseline"] = run + [args.baseline_wasm, "--"]
            # This baseline has no input archive. Prime the runtime cache before sampling.
            subprocess.run(commands["baseline"] + ["--bench", args.workload, "--warmup", "1", "--iters", "1"],
                           stdout=subprocess.DEVNULL, check=True)
        params = ["--bench", args.workload, "--warmup", "20", "--iters", str(args.iters)]
        samples = []
        order = list(commands)
        expected = None
        for trial in range(1, args.rounds + 1):
            for name in order:
                output = subprocess.check_output(commands[name] + params, text=True)
                rows = parse_bench_output(output)
                row = rows[args.workload]
                if (len(rows) != 1 or len(row["warmup"]) != 20
                        or len(row["measure"]) != args.iters):
                    raise ValueError(f"Unexpected sample count from {name}")
                if expected is None:
                    expected = row["checksum"]
                if row["checksum"] != expected:
                    raise ValueError(f"Checksum mismatch from {name}")
                timing = stats(row["measure"])
                samples.append(dict(trial=trial, runtime=name, **timing))
                print(f"{trial} {name:9} median {timing['median']:.3f} ms "
                      f"p95 {timing['p95']:.3f} ms")
            order = order[1:] + order[:1]
        result = dict(workload=args.workload, checksum=expected, warmup=20, results=samples)
        path = RESULTS / f"repeat_{args.workload}.json"
        path.write_text(json.dumps(result, indent=2))
        print(f"Saved {path}")


if __name__ == "__main__":
    main()
