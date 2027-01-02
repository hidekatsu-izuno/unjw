#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat > "$work/Sums.java" <<'JAVA'
public class Sums {
    private static int sum(int... xs) {
        int s=0;
        for(int x : xs) s += x;
        return s;
    }
    private static int[] saved;
    private static int capture(int... xs) { saved=xs; return xs[0]; }
    static int side;
    static int next(int x) { side=side*10+x; return x; }
    public static int fixed(int n) {
        return sum() + sum(n) + sum(n, 7, n) + sum(1,2,3,4,5,6,7,8,9,10,11,n);
    }
    public static int general(int n) {
        int[] a={n, 12};
        int x=sum(a) + sum(next(1),next(2),next(3)) + capture(7,8,n);
        if (saved[2]!=n || side!=123) return -1;
        return x + nullCase();
    }
    private static int nullCase() {
        try { return sum((int[])null); } catch (NullPointerException e) { return 0; }
    }
    public static void main(String[] args) {
        int n = Integer.parseInt(args[1]);
        System.out.println(args[0].equals("fixed") ? fixed(n) : general(n));
    }
}
JAVA
javac --release 17 -d "$work" "$work/Sums.java"
jar cfe "$work/app.jar" Sums -C "$work" Sums.class
for method in fixed general; do
    "$cli" wasm --java-version 25 --entry "Sums.$method(I)I" --lifetime-report "$work/$method.json" \
        "$work/app.jar" -o "$work/$method.wasm"
    for n in 0 -17 2147483647; do
        java -jar "$work/app.jar" "$method" "$n" > "$work/ref"
        "$cli" run --invoke "Sums.$method" "$work/$method.wasm" -- "$n" > "$work/out"
        diff -u "$work/ref" "$work/out"
    done
done
python3 - "$work/fixed.wasm" <<'PY'
import io, json, sys
from pathlib import Path
for method in ("fixed", "general"):
    report = json.loads(Path(sys.argv[1]).with_name(method + ".json").read_text())
    entries = [entry for m in report["methods"] if m["class"]=="Sums" and m["method"]==method
               for entry in m["sites"].values() if entry["allocated_type"]=="[I"]
    assert len(entries) == (4 if method=="fixed" else 3), entries
    eliminated = [entry for entry in entries if entry["decision"]=="varargs_sum"]
    assert len(eliminated) == (4 if method=="fixed" else 0), entries
    assert all(entry["max_live_objects"]==0 for entry in eliminated)
def integer(f):
    n=shift=0
    while True:
        b=f.read(1)[0]
        n|=(b&127)<<shift
        if b<128:return n
        shift+=7
data = open(sys.argv[1],'rb').read()
f = io.BytesIO(data)
f.seek(8)
while tag:=f.read(1):
    section=io.BytesIO(f.read(integer(f)))
    if tag==b'\x0a':
        n=integer(section)
        body=section.read(integer(section))
        print("fixed:",len(data),"bytes, entry",len(body),"bytes, array.new_default",body.count(b'\xfb\x07'))
        assert b'\xfb\x07' not in body
        break
else:
    raise AssertionError("missing code section")
PY
