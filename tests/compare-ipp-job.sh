#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/IppJobProbe.java
jar cfe "$work/app.jar" IppJobProbe -C "$work/classes" .
"$cli" wasm --java-version "${UNJW_JAVA_VERSION:-25}" "$work/app.jar" -o "$work/app.wasm"
"$cli" run "$work/app.wasm" >"$work/offline"
grep -qx offline "$work/offline"
for uri in http://printer/ ipp://user@printer/ ipps://printer/path#fragment ipp://printer:99999/; do
    if "$cli" run --ipp-uri "$uri" "$work/app.wasm" >"$work/out" 2>"$work/err"; then
        echo "accepted invalid printer URI $uri" >&2
        exit 1
    fi
    grep -q -- '--ipp-uri' "$work/err"
done
python3 tests/fixtures/ipp_server.py --output "$work/jobs" -- "$cli" run "$work/app.wasm" >"$work/actual"
printf 'sent\ncomplete\nend\nsingle use\n' | diff -u - "$work/actual"
python3 - "$work/jobs" <<'PY'
from pathlib import Path
import sys
root = Path(sys.argv[1])
assert len(list(root.glob("*.ipp"))) == 2
for job in (1, 2):
    body = (root / f"{job}.ipp").read_bytes()
    assert body[:4] == bytes([1, 1, 0, 2])
    assert b"image/png" in body and b"ipp://127.0.0.1:" in body
    assert (root / f"{job}.bin").read_bytes() == bytes([0, 3, 13, 10, 255])
    if job == 1:
        assert "試験".encode() in body
        assert b"copies\x00\x04\x00\x00\x00\x03" in body
PY
python3 tests/fixtures/ipp_server.py --config --reject --output "$work/errors" -- "$cli" run "$work/app.wasm" >"$work/rejected"
printf 'failed\nend\nrejected\n' | diff -u - "$work/rejected"
python3 tests/fixtures/ipp_server.py --job-state 3 --output "$work/pending" -- "$cli" run "$work/app.wasm" >"$work/queued"
printf 'sent\nend\nsingle use\n' | diff -u - "$work/queued"
echo "PASS IppJobProbe"
