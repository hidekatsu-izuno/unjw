#!/usr/bin/env bash
# Inheriting a marker should not add more concrete ref.test branches.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for count in 0 8 32; do
    mkdir "$work/$count"
    {
        cat <<'JAVA'
public class Marker {
    interface Mark { int get(); }
    static class Base implements Mark { public int get() { return 0; } }
    static class Other implements Mark { public int get() { return 1; } }
    static boolean hit(Object x) { return x instanceof Mark; }
    static boolean markers(Object x) {
        return x instanceof Cloneable && x instanceof java.io.Serializable;
    }
    public static int run(int n) {
        Object x = switch (n) {
            case -1 -> null;
            case -2 -> new Object();
            case -3 -> new Other();
            case -4 -> (Mark) () -> 7;
            case -5 -> new int[1];
            case -6 -> new Base[0];
JAVA
        for ((i=0;i<count;i++)); do
            echo "case $i -> new Child$i();"
        done
        echo 'default -> new Base(); }; return (hit(x) ? 1 : 0) + (markers(x) ? 2 : 0); }'
        for ((i=0;i<count;i++)); do
            echo "static class Child$i extends Base {}"
        done
        echo 'public static int all(int n) { int hash = 0; for (int i=-6; i<=n; i++) hash = hash*31+run(i); return hash; }'
        echo 'public static void main(String[] a) { System.out.println(all(32)); } }'
    } > "$work/Marker.java"
    javac --release 17 -d "$work/$count" "$work/Marker.java"
    jar cfe "$work/app.jar" Marker -C "$work/$count" .
    "$cli" wasm --java-version 25 --entry 'Marker.all(I)I' "$work/app.jar" -o "$work/$count.wasm"
    java -jar "$work/app.jar" > "$work/expected"
    "$cli" run --invoke Marker.all "$work/$count.wasm" -- 32 > "$work/actual"
    diff -u "$work/expected" "$work/actual"
done
python3 - "$work" <<'PY'
import io, pathlib, sys
def integer(data):
    value = shift = 0
    while True:
        b = data.read(1)[0]
        value |= (b & 127) << shift
        if b < 128:
            return value
        shift += 7
def measure(count):
    src = io.BytesIO((pathlib.Path(sys.argv[1]) / f"{count}.wasm").read_bytes())
    src.seek(8)
    while tag := src.read(1):
        data = io.BytesIO(src.read(integer(src)))
        if tag == b'\x0a':
            bodies = [data.read(integer(data)) for _ in range(integer(data))]
            # no locals, block i32, i32.const 1, local.get 0, ref.test
            tests = [b for b in bodies if b.startswith(bytes.fromhex('00 02 7f 41 01 20 00 fb 14'))]
            sizes = sorted((len(b), b.count(b'\xfb\x14')) for b in tests)
            print(count, "children, helper bytes and tests", sizes)
            # Mark has exactly three independent implementations (Base, Other, lambda).
            # The array marker interfaces also cover compiler-generated support types.
            assert sum(n == 3 for _, n in sizes) == 1
            return next(size for size, n in sizes if n == 3)
results = [measure(n) for n in (0, 8, 32)]
assert results[0] == results[1] == results[2]
PY
