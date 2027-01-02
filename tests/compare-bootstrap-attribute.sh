#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -g -d "$work/classes" tests/fixtures/BootstrapAttributeProbe.java
cp "$work/classes/"'BootstrapAttributeProbe$Sample.class' "$work/classes/sample.bin"
# A dynamic constant appears as an argument to its own bootstrap method.
# Parse this graph without loading the class or attempting to resolve it.
python3 - "$work/classes/cycle.bin" <<'PY'
from pathlib import Path
from struct import pack
import sys

def words(*values):
    return pack(">" + "H" * len(values), *values)

def utf8(value):
    return bytes([1]) + words(len(value)) + value

def ref(tag, *indices):
    return bytes([tag]) + words(*indices)

cp = ref(7, 2) + utf8(b"Cycle") + ref(7, 4) + utf8(b"java/lang/Object")
cp += utf8(b"BootstrapMethods") + bytes([15, 6]) + words(7)
cp += ref(10, 1, 8) + ref(12, 9, 10) + utf8(b"bootstrap") + utf8(b"()Ljava/lang/Object;")
cp += ref(17, 0, 12) + ref(12, 13, 14) + utf8(b"example") + utf8(b"Ljava/lang/Object;")
header = words(0xcafe, 0xbabe, 0, 69, 15)
body = words(0x21, 1, 3, 0, 0, 0, 1, 5, 0, 8, 1, 6, 1, 11)
Path(sys.argv[1]).write_bytes(header + cp + body)
PY
jar cfe "$work/app.jar" BootstrapAttributeProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "" "$work/app.wasm" >"$work/actual"
diff -u "$work/ref" "$work/actual"
echo "PASS BootstrapAttributeProbe"
