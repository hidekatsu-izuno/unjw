"""Measure each CLI with its own Wasm and empty, isolated Linux AOT caches."""
from pathlib import Path
from statistics import median
import subprocess
import sys
import tempfile
import time

from configuration_blocks import check_blocks


def sample(argv, directory, api):
    start = time.monotonic_ns()
    result = subprocess.check_output([*argv, "--", api], env={"PATH": ""}, cwd=directory,
                                     text=True, timeout=120)
    elapsed = time.monotonic_ns() - start
    flag, first, repeat = map(int, result.split())
    if flag or min(first, repeat) < 0:
        raise AssertionError((api, result))
    return elapsed, first, repeat


def cache_entry(directory):
    path, = directory.glob("*.cwasm")
    stat = path.stat()
    return path.name, stat.st_ino, stat.st_size, stat.st_mtime_ns


def measure(builds, jar, version, work):
    samples = {}
    commands = []
    for label, cli in builds:
        wasm = work / (label + ".wasm")
        # 38d1aa671 predates the command rename and the split network flags.
        legacy = label == "before"
        action = "compile" if legacy else "wasm"
        network = "--allow-net" if legacy else "--allow-outgoing"
        subprocess.run([cli, action, "--java-version", version, jar, "-o", wasm],
                       check=True, env={"PATH": ""}, cwd=work, timeout=120)
        check_blocks(wasm, False)
        print(f"Java {version} {label} wasm_bytes={wasm.stat().st_size}", flush=True)
        commands.append((label, [cli, "run", "--allow-dir", "", network, "", wasm]))
    # Balance which executable runs first. Each round starts without compiled
    # code, then measures a fresh process per API with the same cached module.
    for run in range(4):
        for label, command in commands[::1 if run % 2 == 0 else -1]:
            cache = work / f"{label}-{run}"
            cache.mkdir(mode=0o700)
            argv = [*command[:-1], "--aot-cache-dir", cache, command[-1]]
            cold = sample(argv, work, "none")
            samples.setdefault((label, "empty-cache"), []).append(cold)
            entry = cache_entry(cache)
            for api in ("none", "logging", "net", "jaxp"):
                warm = sample(argv, work, api)
                samples.setdefault((label, api), []).append(warm)
                if cache_entry(cache) != entry:
                    raise AssertionError("AOT cache replaced during a warm sample")
    for (label, api), rows in samples.items():
        elapsed, first, repeat = map(median, zip(*rows))
        result = f"Java {version} {label} {api} process_ms={elapsed / 1e6:.3f}"
        if api not in ("empty-cache", "none"):
            result += f" first_ns={first} repeat_ns={repeat}"
        print(result, flush=True)


def main():
    current, jar, baseline, *versions = sys.argv[1:]
    builds = [("current", Path(current).resolve(strict=True))]
    if baseline:
        builds.insert(0, ("before", Path(baseline).resolve(strict=True)))
    for label, cli in builds:
        check_blocks(cli, label == "current")
        print(f"{label} cli_bytes={cli.stat().st_size}", flush=True)
    jar = Path(jar).resolve(strict=True)
    for version in versions:
        with tempfile.TemporaryDirectory() as tmp:
            measure(builds, jar, version, Path(tmp).resolve())


if __name__ == "__main__":
    main()
