#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -d "$work/classes" tests/fixtures/{ClassAnnotationsProbe,AnnotationAttributesProbe}.java
cp "$work/classes/"'ClassAnnotationsProbe$Sample.class' "$work/classes/annotated.bin"
cp "$work/classes/"'ClassAnnotationsProbe$Defaults.class' "$work/classes/defaults.bin"
python3 - "$work/classes/raw.bin" <<'PY'
from struct import pack
from pathlib import Path
import sys

def words(*values):
    return pack('>' + 'H' * len(values), *values)

def utf8(data):
    return bytes([1]) + words(len(data)) + data

def attrs(*entries):
    return words(len(entries)) + b''.join(pack('>HI', name, len(data)) + data
                                           for name, data in entries)

# Class, field, method and Code each have their own attribute table.
pool = utf8(b'Raw') + bytes([7]) + words(1) + utf8(b'java/lang/Object') + bytes([7]) + words(3)
pool += b''.join(map(utf8, [b'X', b'SourceDebugExtension', b'f', b'I', b'm', b'()V', b'Code']))
header = words(0xcafe, 0xbabe, 0, 69, 12) + pool + words(0x21, 2, 4, 0)
field = words(1, 1, 7, 8) + attrs((5, b'field'))
code = words(0, 0, 0, 1) + bytes([177]) + words(0) + attrs((5, b'code'))
method = words(1, 9, 9, 10) + attrs((11, code), (5, b'method'))
tail = attrs((5, b''), (6, bytes([0, 255, 128])), (5, bytes([1, 0, 254])))
Path(sys.argv[1]).write_bytes(header + field + method + tail)
PY
for probe in AnnotationAttributesProbe ClassAnnotationsProbe; do
    jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
    "$java" -jar "$work/app.jar" >"$work/ref"
    "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "" "$work/app.wasm" >"$work/actual"
    diff -u "$work/ref" "$work/actual"
    echo "PASS $probe"
done
