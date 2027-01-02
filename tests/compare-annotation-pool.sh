#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -g -d "$work/classes" tests/fixtures/AnnotationPoolProbe.java
for name in Sample Marker; do
    cp "$work/classes/AnnotationPoolProbe\$$name.class" "$work/classes/$name.bin"
done
# Keep equal entries at different indices. javac normally interns these.
python3 - "$work/classes/duplicate.bin" <<'PY'
import struct, sys
from pathlib import Path

def words(*values):
    return struct.pack(">" + "H" * len(values), *values)

def utf8(value):
    return bytes([1]) + words(len(value)) + value

cp = utf8(b"Duplicates") + bytes([7]) + words(1)
cp += utf8(b"java/lang/Object") + bytes([7]) + words(3)
cp += utf8(b"RuntimeVisibleAnnotations") + utf8(b"LMarker;") * 2
cp += utf8(b"number") * 2 + (bytes([3]) + words(0, 42)) * 2
cp += utf8(b"text") + utf8(b"same") * 2
data = words(1, 7, 2, 9) + b'I' + words(11, 12) + b's' + words(14)
header = words(0xcafe, 0xbabe, 0, 69, 15)
Path(sys.argv[1]).write_bytes(header + cp + words(0x21, 2, 4, 0, 0, 0, 1, 5, 0, len(data)) + data)
PY
jar cfe "$work/app.jar" AnnotationPoolProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "" "$work/app.wasm" >"$work/actual"
diff -u "$work/ref" "$work/actual"
echo "PASS AnnotationPoolProbe"
