#!/usr/bin/env bash
# Compare compiler output for a single JAR with runtime-selected proxy interfaces.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=ObjectStreamRuntimeProxyProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_CLI:-target/debug/unjw}"; fi
printf 'CLI\tWasm bytes\timports\tfunctions\tcode bytes\tdata bytes\n'
for cli in "$@"; do
    "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
    python3 - "$cli" "$work/app.wasm" <<'PY'
from pathlib import Path
import sys

def read_size(stream):
    result = 0
    for shift in range(0, 35, 7):
        byte = stream.read(1)[0]
        result |= (byte & 127) << shift
        if byte < 128:
            return result
    raise ValueError("invalid section size")

path = Path(sys.argv[2])
sizes, counts = {}, {}
with path.open("rb") as stream:
    if stream.read(8) != b"\0asm\1\0\0\0":
        raise ValueError("expected a core Wasm module")
    while section := stream.read(1):
        kind = section[0]
        size = read_size(stream)
        end = stream.tell() + size
        sizes[kind] = size
        if kind in (2, 3):
            counts[kind] = read_size(stream)
        stream.seek(end)
print(sys.argv[1], path.stat().st_size, counts.get(2, 0), counts[3],
      sizes[10], sizes.get(11, 0), sep="\t")
PY
done
