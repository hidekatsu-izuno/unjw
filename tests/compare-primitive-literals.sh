#!/usr/bin/env bash
# Check fresh Java arrays, signed and unsigned loads, and deduplicated backing data.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
python3 - "$work" <<'PY'
from pathlib import Path
import sys
work = Path(sys.argv[1])
for n in (16, 256, 1024):
    data = ','.join(str(i % 256 - 128) for i in range(n))
    (work / f"Table{n}.java").write_text(f"""
public class Table{n} {{
    static byte[] a() {{ return new byte[]{{{data}}}; }}
    static byte[] b() {{ return new byte[]{{{data}}}; }}
    public static int run(int x) {{
        byte[] a = a(), b = b();
        a[x] = 100;
        if (a == b || a == a() || a[x] != 100 || b[x] != a()[x]) return 0;
        int h = 1;
        for (byte v : b) h = h*31 + v;
        return h;
    }}
    public static void main(String[] args) {{ System.out.println(run(3)); }}
}}""")
values = {
    "byte": ["-128","-1","0","127"], "boolean": ["false","true"],
    "short": ["-32768","-3","32767"], "char": ["65535","0","32768"],
    "long": ["9223372036854775807L","-10L","0L"], "int": ["-2147483648","7","123456789"],
    "float": ["-0.0f","1.25f","-34.75f"], "double": ["-0.0","123.75","-11.0"],
}
with (work / 'AllArrays.java').open("w") as f:
    print('public class AllArrays { static int calls; static int next(){return ++calls;}',file=f)
    print('public static int run(int n) { int h=17;',file=f)
    for ty, literals in values.items():
        expr = {"boolean":"(v ? 1 : 0)", "float":"Float.floatToRawIntBits(v)",
                "double":"(int)(Double.doubleToRawLongBits(v) >>> 32)"}.get(ty,"(int)v")
        print(f'for ({ty} v : new {ty}[]{{{",".join(literals*10)}}}) h = 31*h + {expr};',file=f)
    print('int[] mixed = new int[]{'+','.join(['1']*30+['next()','n','next()'])+'};',file=f)
    print('return h + mixed[30]*100 + mixed[31]*10 + mixed[32]; }',file=f)
    print('public static void main(String[] a) { System.out.println(run(3)); }}',file=f)
PY
javac --release 17 -d "$work" "$work"/*.java
for name in Table16 Table256 Table1024 AllArrays; do
    jar cfe "$work/app.jar" "$name" -C "$work" "$name.class"
    "$cli" wasm --java-version 25 --entry "$name.run(I)I" "$work/app.jar" -o "$work/$name.wasm"
    java -jar "$work/app.jar" > "$work/ref"
    "$cli" run --invoke "$name.run" "$work/$name.wasm" -- 3 > "$work/out"
    diff -u "$work/ref" "$work/out"
done
python3 - "$work" <<'PY'
from pathlib import Path
import sys
for file in sorted(Path(sys.argv[1]).glob("*.wasm")):
    data = file.read_bytes()
    print(file.name,len(data),"bytes")
    if file.stem.startswith("Table"):
        n = int(file.stem[5:])
        literal = bytes((i+128)%256 for i in range(n))
        assert data.count(literal) == 1
PY
