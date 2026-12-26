"""Run on each native OS. Linux/WSL: tools/low-load python3 tests/compare-native-watch.py"""
import argparse
import difflib
import os
from pathlib import Path
import platform
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def run(*args, cwd):
    return subprocess.check_output(args, cwd=cwd, timeout=90, text=True)


def compare(java, cli, work):
    settings = subprocess.check_output(
        [java, "-XshowSettings:properties", "-version"], stderr=subprocess.STDOUT, text=True)
    version = re.search(r"java\.specification\.version = (?:1\.)?(\d+)", settings)[1]
    for probe in ("ExtendedWatchProbe", "WatchLatencyProbe"):
        with tempfile.TemporaryDirectory(dir=work) as case:
            ref, guest = Path(case) / "reference", Path(case) / "guest"
            ref.mkdir()
            guest.mkdir()
            jar = work / (probe + ".jar")
            expected = run(java, "-XX:-UsePerfData", "-jar", jar, cwd=ref)
            actual = run(cli, "run", "--java-version", version, "--allow-dir", f"{guest}::.", jar,
                         cwd=work)
            if probe == "ExtendedWatchProbe":
                if expected != actual:
                    raise AssertionError("".join(difflib.unified_diff(
                        expected.splitlines(True), actual.splitlines(True), "JDK", "unjw")))
                print(f"PASS {probe} Java {version} {platform.system()}", flush=True)
                continue
            # A poller may miss a file created and removed between two scans.
            # Notification times and transient events are observations, not golden values.
            for name, line in (("JDK", expected), ("unjw", actual)):
                if not re.fullmatch(r"create_us=\d+ delete_us=\d+ brief_create=(true|false) brief_delete=(true|false)", line.strip()):
                    raise AssertionError(line)
                print(f"Java {version} {name} {line.strip()}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, default=ROOT / "target/debug" /
                        ("unjw.exe" if os.name == "nt" else "unjw"))
    parser.add_argument("java", nargs="*", default=["java"])
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp).resolve()
        classes = work / "classes"
        classes.mkdir()
        probes = ("ExtendedWatchProbe", "WatchLatencyProbe")
        run("javac", "-source", "8", "-target", "8", "-Xlint:-options", "-d", classes,
            *(ROOT / "tests/fixtures" / (p + ".java") for p in probes), cwd=work)
        for probe in probes:
            run("jar", "cfe", probe + ".jar", probe, "-C", classes, ".", cwd=work)
        for java in args.java:
            compare(str(Path(java).resolve()) if Path(java).is_file() else java, args.cli.resolve(), work)


if __name__ == "__main__":
    main()
