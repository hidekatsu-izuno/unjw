#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 17 -d "$work/classes" tests/fixtures/ParallelThreadProbe.java
jar cfe "$work/app.jar" ParallelThreadProbe -C "$work/classes" .
java -jar "$work/app.jar" > "$work/expected"
UNJW_TRACE_OPTIMIZATIONS=1 "$cli" compile --java-version 25 "$work/app.jar" -o "$work/app.wasm"
grep -aq 'thread-range-submit' "$work/app.wasm"
grep -aq 'thread-reduce' "$work/app.wasm"
for limit in 1 2 4; do
    UNJW_TRACE_COMPUTE=1 "$cli" run --max-cpus "$limit" "$work/app.wasm" >"$work/result" 2>"$work/trace" || {
        cat "$work/trace" >&2
        exit 1
    }
    cat "$work/trace"
    diff -u "$work/expected" "$work/result"
    python3 - "$work/trace" "$limit" <<'PY'
import re, sys
text = open(sys.argv[1]).read()
limit = int(sys.argv[2])
starts = re.findall(r"unjw thread submit=(\d+)", text)
ends = re.findall(r"unjw thread join=(\d+)", text)
assert len(set(starts)) == len(starts) and sorted(starts) == sorted(ends)
assert all(int(n) < limit for n in re.findall(r"unjw thread submit=\d+ pending=(\d+)", text))
if limit > 1 and re.search(r"after_cgroup=[2-9]", text):
    assert starts, text
PY
done
