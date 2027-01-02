#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -g -parameters -d "$work/classes" tests/fixtures/AttributePoolProbe.java
cp "$work/classes/"'AttributePoolProbe$Parent.class' "$work/classes/parent.bin"
cp "$work/classes/"'AttributePoolProbe$Sample.class' "$work/classes/sample.bin"
cp "$work/classes/AttributePoolProbe.class" "$work/classes/outer.bin"
# Two unknown attributes use the same name at different indices. SourceFile
# also targets the second copy of both its name and its value.
python3 - "$work/classes/duplicate.bin" <<'PY'
from pathlib import Path
from struct import pack
import sys

def words(*values):
    return pack(">" + "H" * len(values), *values)

def utf8(value):
    return bytes([1]) + words(len(value)) + value

cp = utf8(b"Duplicate") + bytes([7]) + words(1)
cp += utf8(b"java/lang/Object") + bytes([7]) + words(3)
cp += utf8(b"Extra") * 2 + utf8(b"SourceFile") * 2 + utf8(b"Duplicate.java") * 2
header = words(0xcafe, 0xbabe, 0, 69, 11)
body = words(0x21, 2, 4, 0, 0, 0, 3, 5, 0, 0, 8, 0, 2, 10, 6, 0, 0)
Path(sys.argv[1]).write_bytes(header + cp + body)
PY
jar cfe "$work/app.jar" AttributePoolProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "" "$work/app.wasm" >"$work/actual"
diff -u "$work/ref" "$work/actual"
echo "PASS AttributePoolProbe"
