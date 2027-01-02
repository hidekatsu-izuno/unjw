#!/usr/bin/env bash
# Compare readAllBytes on one Wasm across runtimes, with one fresh process per read.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work" tests/fixtures/ResourceTransferProbe.java
python3 - "$work" <<'PY'
from pathlib import Path
import sys, zipfile

work = Path(sys.argv[1])
with zipfile.ZipFile(work / "app.jar", "w", compression=zipfile.ZIP_DEFLATED) as jar:
    jar.writestr("META-INF/MANIFEST.MF", "Manifest-Version: 1.0\r\nMain-Class: ResourceTransferProbe\r\n\r\n")
    jar.write(work / "ResourceTransferProbe.class", "ResourceTransferProbe.class")
    # Distinct 256 KiB blocks prevent deduplication of the 32 MiB body.
    with jar.open("data.bin", "w") as data:
        for i in range(128):
            data.write(bytes([i, 127 - i, 43, 255 - i]) * 65536)
PY
"$java" -jar "$work/app.jar" >"$work/expected"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
python3 - "$work" "$@" "$cli" <<'PY'
from pathlib import Path
from statistics import median
import subprocess, sys, time

work = Path(sys.argv[1])
expected = (work / "expected").read_text().splitlines()[:3]
samples = {cli: [] for cli in sys.argv[2:]}
for run in range(6):
    for cli in reversed(samples) if run % 2 else samples:
        cmd = ["/usr/bin/time", "-o", work / "rss", "-f", "%M", cli, "run", work / "app.wasm"]
        start = time.monotonic_ns()
        output = subprocess.check_output(cmd, text=True).splitlines()
        total = time.monotonic_ns() - start
        if output[:3] != expected or len(output) != 4:
            raise SystemExit(f"{cli} returned unexpected length, checksum or EOF: {output}")
        if run:
            samples[cli].append((int(output[3]), total, int((work / "rss").read_text())))
for cli, rows in samples.items():
    read, total, rss = map(median, zip(*rows))
    print(f"{cli}  readAllBytes {read / 1e6:.3f} ms  process {total / 1e6:.3f} ms  peak RSS {rss} KiB")
PY
