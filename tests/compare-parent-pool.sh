#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -g -d "$work/classes" tests/fixtures/ParentPoolProbe.java
cp "$work/classes/"'ParentPoolProbe$Sample.class' "$work/classes/sample.bin"
# Use an ordinary binary resource to retain otherwise unused constants.
python3 - "$work/classes/large.bin" <<'PY'
from pathlib import Path
from struct import pack
import sys

def utf8(text):
    return pack(">BH", 1, len(text)) + text

header = pack(">IHHH", 0xcafebabe, 0, 69, 32773)
pool = utf8(b"Large") + pack(">BH", 7, 1)
pool += utf8(b"java/lang/Object") + pack(">BH", 7, 3)
pool += b"".join(pack(">Bi", 3, i) for i in range(32768))
body = pack(">7H", 0x21, 2, 4, 0, 0, 0, 0)
Path(sys.argv[1]).write_bytes(header + pool + body)
PY
jar cfe "$work/app.jar" ParentPoolProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "" "$work/app.wasm" >"$work/actual"
diff -u "$work/ref" "$work/actual"
echo "PASS ParentPoolProbe"
if [[ ${1:-} == --measure ]]; then
    "$cli" run --allow-dir "" "$work/app.wasm" -- measure
fi
