#!/usr/bin/env bash
# Linux. Run with tools/low-load and a local Commons Codec JAR.
set -euo pipefail
cd "$(dirname "$0")/.."
lib=${COMMONS_CODEC_JAR:-$HOME/.m2/repository/commons-codec/commons-codec/1.17.1/commons-codec-1.17.1.jar}
[[ -f $lib ]] || { echo "Set COMMONS_CODEC_JAR to commons-codec-1.17.1.jar" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
javac -Xlint:-options --release 8 -cp "$lib" -d "$work/classes" tests/fixtures/CharsetRetentionMeasure.java
ln -s "$(realpath "$lib")" "$work/commons-codec.jar"
printf 'Class-Path: commons-codec.jar\n' >"$work/manifest"
jar cmef "$work/manifest" CharsetRetentionMeasure "$work/app.jar" -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"

python3 - "$work" "$java" "$cli" "${1:-3}" <<'PY'
from pathlib import Path
from select import select
from statistics import median
from subprocess import PIPE, Popen, check_output
import sys

work, java, cli, runs = sys.argv[1:]
cases = {
    "UTF-8": "日本語", "Shift_JIS": "日本語", "windows-31j": "日本語",
    "EUC-JP": "日本語", "EUC-KR": "한국어", "Big5": "中文",
    "GB2312": "中文", "x-windows-949": "한국어", "x-windows-950": "中文",
    "GBK": "中文", "GB18030": "中文𠀀",
}
stages = ["warmup", "baseline", "first", "repeat"]

def sample(args, reference):
    with Popen([cli, "run", work + "/app.wasm", "--", *args],
               stdin=PIPE, stdout=PIPE, bufsize=0) as child:
        try:
            measurements = []
            for stage, expected in zip(stages, reference):
                if not select([child.stdout], [], [], 60)[0]:
                    raise TimeoutError((args, stage))
                fields = child.stdout.readline().split()
                if len(fields) != 4 or fields[0].decode() != stage or fields[:2] != expected:
                    raise ValueError((args, expected, fields))
                # The app waits for one byte after each explicit GC. Anonymous
                # RSS includes committed host/guest pages, not file mappings.
                lines = Path(f"/proc/{child.pid}/smaps_rollup").read_text().splitlines()
                anon = next(int(s.split()[1]) for s in lines if s.startswith("Anonymous:"))
                measurements.append((int(fields[2]), anon, int(fields[3])))
                child.stdin.write(b"+")
            if child.wait(timeout=60) or child.stdout.read():
                raise RuntimeError(args)
        finally:
            if child.poll() is None:
                child.kill()
    return [(current[0] - previous[0], current[1] - previous[1], current[2] / 1e6)
            for previous, current in zip(measurements[1:], measurements[2:])]

print("charset\tfirst_heap_B\tfirst_anon_KiB\tfirst_ms\trepeat_heap_B\trepeat_anon_KiB\trepeat_ms")
for args in cases.items():
    out = check_output([java, "-jar", work + "/app.jar", *args], input=b"++++")
    reference = [line.split()[:2] for line in out.splitlines()]
    if len(reference) != len(stages):
        raise ValueError(out)
    samples = [sample(args, reference) for _ in range(int(runs))]
    print(args[0], *(median(s[i][j] for s in samples) for i in range(2) for j in range(3)),
          sep="\t", flush=True)
PY
