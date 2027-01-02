#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=FontCollectionProbe
javac --release 11 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
cd "$work"
cp "${UNJW_DEJAVU_SANS:-/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf}" sans.ttf
python3 - sans.ttf "${UNJW_DEJAVU_SERIF:-/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf}" <<'PY'
import struct, sys
from pathlib import Path
data = bytearray(struct.pack(">4sIIII", b"ttcf", 65536, 2, 0, 0))
for i, path in enumerate(sys.argv[1:]):
    face = bytearray(Path(path).read_bytes())
    struct.pack_into(">I", data, 12 + 4*i, len(data))
    for j in range(struct.unpack_from(">H", face, 4)[0]):
        pos = 20 + 16*j
        struct.pack_into(">I", face, pos, len(data) + struct.unpack_from(">I", face, pos)[0])
    data.extend(face)
    data.extend(bytes(-len(data) % 4))
Path("pair.ttc").write_bytes(data)
PY
java=${UNJW_REFERENCE_JAVA:-java}
"$java" -Djava.awt.headless=true -jar app.jar >expected
"$cli" wasm app.jar -o app.wasm
"$cli" run --allow-dir . app.wasm >actual
diff -u expected actual
echo "PASS $probe"
