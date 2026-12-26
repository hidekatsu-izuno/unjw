#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
args=()
files=(lab.jpg xyz.jpg stages-lab.jpg stages-xyz.jpg float{0..3}.jpg matrix.jpg curves.jpg legacy partial{0..2}.jpg)
while [[ ${1:-} == --profile || ${1:-} == --legacy-profile ]]; do
    if [[ $1 == --profile ]]; then
        args+=(device "$(realpath "$2")")
        files+=(device.jpg)
    else
        args+=(legacy-device "$(realpath "$2")")
        files+=(legacy-device)
    fi
    shift 2
done
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
javac --release 8 -Xlint:-options -d "$work/generator" tests/fixtures/ImageJpeg{CmykProbe,IccWriter,CmykIccWriter}.java
javac --release 8 -Xlint:-options -d "$work/probe" tests/fixtures/{ImageJpegCmykIccProbe,IccIntentProbe}.java
jar cfe "$work/app.jar" ImageJpegCmykIccProbe -C "$work/probe" ImageJpegCmykIccProbe.class
jar cfe "$work/intent.jar" IccIntentProbe -C "$work/probe" IccIntentProbe.class
(cd "$work"; java -cp generator ImageJpegCmykIccWriter "${args[@]}")
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    (cd "$work"; "$java" -Djava.awt.headless=true -jar app.jar reference "${files[@]}") >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "$work::." "$work/app.wasm" -- guest "${files[@]}" >"$work/actual"
    profiles=(display{0..3}.icc printer{0..3}.icc)
    (cd "$work"; "$java" -Djava.awt.headless=true -jar intent.jar "${profiles[@]}") >>"$work/expected"
    "$cli" wasm --java-version "$version" "$work/intent.jar" -o "$work/intent.wasm"
    "$cli" run --allow-dir "$work::." "$work/intent.wasm" -- "${profiles[@]}" >>"$work/actual"
    # Only color conversion can differ by one unit. Original ink samples must match.
    python3 - "$work/expected" "$work/actual" <<'PY'
from pathlib import Path
import sys
expected, actual = (Path(p).read_text().splitlines() for p in sys.argv[1:])
if not expected or len(expected) != len(actual):
    raise SystemExit("missing CMYK output")
for i, (a, b) in enumerate(zip(expected, actual), 1):
    label, *x = a.split()
    key, *y = b.split()
    if label != key or len(x) != len(y) or any(abs(int(u) - int(v)) > (label in ("read", "store")) for u, v in zip(x, y)):
        raise SystemExit(f"line {i}: {a} != {b}")
PY
    echo "PASS ImageJpegCmykIccProbe and IccIntentProbe (Java $version)"
done
