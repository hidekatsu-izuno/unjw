#!/usr/bin/env bash
# Linux, JDK 25. Run via tools/low-load after building unjw.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export UNJW_MEASURE_DIR="$work"
classes="$work/web/WEB-INF/classes"
javac --release 17 -d "$classes" tests/fixtures/PatternDeploymentProbe.java
jar cfe "$work/app.war" PatternDeploymentProbe -C "$work/web" .
java -cp "$classes" PatternDeploymentProbe | cut -d' ' -f1-3 >"$work/expected"
cargo test --offline --locked --lib -- --include-ignored --nocapture application_layout_validates emit_pattern_variants
"$cli" wasm --java-version 25 "$work/app.war" -o "$work/cli.wasm"
cmp "$work/cli.wasm" "$work/auto.wasm"
mkdir -m 700 "$work/base" "$work/auto"
for round in {0..6}; do
    order=(base auto)
    if (( round % 2 == 0 )); then order=(auto base); fi
    for name in "${order[@]}"; do
        /usr/bin/time -f '%M %e' -o "$work/$name.$round.time" \
            "$cli" run --aot-cache-dir "$work/$name" "$work/$name.wasm" >"$work/$name.$round.out"
        cut -d' ' -f1-3 "$work/$name.$round.out" > "$work/actual"
        diff -u "$work/expected" "$work/actual"
    done
done
python3 - "$work" <<'PY'
from pathlib import Path
from statistics import median
import sys
root = Path(sys.argv[1])
for name in ("base", "auto"):
    caches = list((root / name).glob("*.cwasm"))
    assert caches
    print(name, "wasm", (root / (name + ".wasm")).stat().st_size,
          "AOT", sum(f.stat().st_size for f in caches))
    timing = [list(map(float, (root / f"{name}.{i}.time").read_text().split())) for i in range(7)]
    print("cold and warm median (RSS KiB, wall s)", timing[0], list(map(median,zip(*timing[1:]))))
    for mode, label in enumerate(("String.matches", "Matcher.matches", "format", "parse")):
        first, warm = [], []
        for i in range(1, 7):
            rows = [list(map(int, line.split())) for line in (root / f"{name}.{i}.out").read_text().splitlines()]
            samples = [ns / count for op, count, result, ns in rows if op == mode]
            assert len(samples) == 8
            first.append(samples[0])
            warm.append(median(samples[3:]))
        print(label, "first ns", median(first), "reuse ns", median(warm))
PY
cargo test --offline --locked --bin unjw deployment_dfa_budget -- --nocapture
