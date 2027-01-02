#!/usr/bin/env bash
# Run one Wasm with the current CLI and, optionally, an earlier CLI.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -d "$work/classes" tests/fixtures/Utf16TransferProbe.java
jar cfe "$work/app.jar" Utf16TransferProbe -C "$work/classes" .
java -jar "$work/app.jar" '日本語🚀' >"$work/jdk"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/saved.jar"
measure() {
    "$1" run "$work/app.wasm" -- '日本語🚀' >"$work/output"
    diff -u <(cut -d' ' -f1,2 "$work/jdk") <(cut -d' ' -f1,2 "$work/output")
    python3 - "$1" "$work/output" <<'PY'
from collections import defaultdict
from statistics import median
from pathlib import Path
import sys

samples = defaultdict(list)
for line in Path(sys.argv[2]).read_text().splitlines()[1:]:
    name, checksum, elapsed = line.split()
    samples[name].append(int(elapsed))
print(sys.argv[1], 'median ns/op (two warmups, five measured batches)')
for name, times in samples.items():
    assert len(times) == 7
    print(name, median(times[2:]))
PY
}
if [[ -n ${1:-} ]]; then measure "$1"; fi
measure "$cli"
