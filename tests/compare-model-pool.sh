#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -d "$work/classes" tests/fixtures/ModelPoolProbe.java
cp "$work/classes/"'ModelPoolProbe$Sample.class' "$work/classes/sample.bin"
# javac interns equal constants. Point each declaration at the second copy.
python3 - "$work/classes" <<'PY'
from pathlib import Path
from struct import pack
import sys

out = Path(sys.argv[1])
def words(*values):
    return pack(">" + "H" * len(values), *values)

def utf8(value):
    return bytes([1]) + words(len(value)) + value

def classes(index):
    return (bytes([7]) + words(index)) * 2

header = words(0xcafe, 0xbabe, 0, 69)
cp = utf8(b"Duplicate") + classes(1) + utf8(b"java/lang/Object") + classes(4)
cp += utf8(b"java/io/Serializable") + classes(7)
cp += utf8(b"value") * 2 + utf8(b"I") * 2 + utf8(b"()I") * 2
body = words(0x421, 3, 6, 1, 9, 1, 1, 11, 13, 0, 1, 0x401, 11, 15, 0, 0)
(out / "duplicate.bin").write_bytes(header + words(16) + cp + body)
cp = utf8(b"java/lang/Object") + classes(1)
(out / "object.bin").write_bytes(header + words(4) + cp + words(0x21, 3, 0, 0, 0, 0, 0))
PY
jar cfe "$work/app.jar" ModelPoolProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "" "$work/app.wasm" >"$work/actual"
diff -u "$work/ref" "$work/actual"
echo "PASS ModelPoolProbe"
