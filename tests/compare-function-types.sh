#!/usr/bin/env bash
# Exercise many separately linked Java methods with a single Wasm signature.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for count in 1 64; do
    {
        echo 'public class Repeated {'
        for ((i=0;i<count;i++)); do
            echo "public static int f$i(int value) { return value; }"
        done
        echo 'public static int run(int x) {'
        for ((i=0;i<count;i++)); do
            echo "x = f$i(x);"
        done
        echo 'return x; }'
        echo 'public static void main(String[] a) { System.out.println(run(Integer.parseInt(a[0]))); } }'
    } > "$work/Repeated.java"
    javac --release 17 -g -d "$work" "$work/Repeated.java"
    jar cfe "$work/app.jar" Repeated -C "$work" Repeated.class
    "$cli" wasm --java-version 25 --entry 'Repeated.run(I)I' "$work/app.jar" -o "$work/$count.wasm"
    java -jar "$work/app.jar" 73 > "$work/expected"
    "$cli" run --invoke Repeated.run "$work/$count.wasm" -- 73 > "$work/actual"
    diff -u "$work/expected" "$work/actual"
done
python3 - "$work" <<'PY'
import io, pathlib, sys
from collections import Counter
def integer(data):
    value = shift = 0
    while True:
        b = data.read(1)[0]
        value |= (b & 127) << shift
        if b < 128:
            return value
        shift += 7
def inspect(count):
    raw = (pathlib.Path(sys.argv[1]) / f"{count}.wasm").read_bytes()
    src = io.BytesIO(raw)
    assert src.read(8) == b'\0asm\x01\0\0\0'
    while tag := src.read(1):
        length = integer(src)
        data = io.BytesIO(src.read(length))
        if tag == b'\x01':
            types = length
        elif tag == b'\x03':
            signatures = Counter(integer(data) for _ in range(integer(data)))
    print(count, "methods,", types, "type bytes,", len(raw), "total bytes,", signatures.most_common(3))
    return types, signatures
small, first = inspect(1)
large, second = inspect(64)
assert large == small
assert sum(second.values()) - sum(first.values()) == 63
assert max(second.values()) >= 64

# Feed the same core through the legacy shared-component reader and lift
# Repeated.run as a scalar (s32) -> s32 component export.
def sized(payload):
    n = len(payload)
    out = bytearray()
    while n >= 128:
        out.append((n & 127) | 128)
        n >>= 7
    out.append(n)
    return bytes(out) + payload
work = pathlib.Path(sys.argv[1])
metadata = sized(b"unjw.shared-core.v1") + b"\x01" + sized(b"Repeated.run") + b"\x01\x02\x02"
def shared(core, metadata):
    export = b"\x01\0" + sized(b"unjw-module") + b"\0\x11\0\0"
    return (b"\0asm\x0d\0\x01\0\x01" + sized(core) + b"\x0b" + sized(export)
            + b"\0" + sized(metadata))
(work / "shared.wasm").write_bytes(shared((work / "64.wasm").read_bytes(), metadata))
# The scalar probe never reads loader packages. Supply its one host import
# through the shared linker, with the exact (eqref, (ref struct), i32) ABI.
stub = b"\0asm\x01\0\0\0"
stub += b"\x01" + sized(bytes.fromhex("01 60 03 6d 64 6b 7f 00"))
stub += b"\x03" + sized(b"\x01\0")
stub += b"\x07" + sized(b"\x01" + sized(b"register-loader-package-name") + b"\0\0")
stub += b"\x0a" + sized(b"\x01\x02\0\x0b")
(work / "runtime.wasm").write_bytes(shared(stub, sized(b"unjw.shared-core.v1") + b"\0"))
PY
"$cli" run --module "unjw:archive-runtime=$work/runtime.wasm" --invoke "repeated-run(73)" "$work/shared.wasm" > "$work/lifted"
diff -u "$work/expected" "$work/lifted"
