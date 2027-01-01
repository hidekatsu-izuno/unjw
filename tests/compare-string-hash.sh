#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
cat > "$work/Hash.java" <<'JAVA'
public class Hash {
    static int count;
    static String next() { return ++count == 1 ? "a" : "b"; }
    static int repeat(String s) {
        return s.hashCode() + s.hashCode() + s.hashCode() + s.hashCode();
    }
    static int changed(String s) {
        int x = s.hashCode();
        s = "next";
        return x + s.hashCode();
    }
    static int loop(String s, int n) {
        int h = 0;
        for (int i=0;i<n;i++) h += s.hashCode() ^ (s.hashCode()+i);
        return h;
    }
    public static int run(int n) {
        if (n < 0) {
            try { return repeat(null); }
            catch (NullPointerException e) { return -123; }
        }
        String s = n == 1 ? "xyz" : n == 2 ? "漢字🚀" : "";
        return repeat(s) + changed(s) + loop(n == 0 ? null : s, n)
            + next().hashCode()*10 + next().hashCode();
    }
    public static void main(String[] a) { System.out.println(run(Integer.parseInt(a[0]))); }
}
JAVA
javac --release 17 -encoding UTF-8 -d "$work" "$work/Hash.java"
jar cfe "$work/app.jar" Hash -C "$work" Hash.class
"$cli" wasm --java-version 25 --entry 'Hash.run(I)I' "$work/app.jar" -o "$work/hash.wasm"
for arg in -1 0 1 2; do
    java -jar "$work/app.jar" "$arg" > "$work/ref"
    "$cli" run --invoke Hash.run "$work/hash.wasm" -- "$arg" > "$work/out"
    diff -u "$work/ref" "$work/out"
done
python3 - "$work/hash.wasm" <<'PY'
import io, re, sys
def num(f):
    x=n=0
    while True:
        b=f.read(1)[0]
        x|=(b&127)<<n
        if b<128:return x
        n+=7
f=open(sys.argv[1],'rb')
f.seek(8)
while tag:=f.read(1):
    s=io.BytesIO(f.read(num(f)))
    if tag==b'\x0a':
        bodies = [s.read(num(s)) for _ in range(num(s))]
        # The result of the first call is saved once, then added three times.
        pattern = rb'\x22(.)\x20\1\x6a\x20\1\x6a\x20\1\x6a'
        hits = [b for b in bodies if re.search(pattern, b, re.S)]
        assert len(hits) == 1, "expected one reused hash in repeat(String)"
        print("repeat(String) body:", len(hits[0]), "bytes")
        break
else:
    raise AssertionError("missing Wasm code section")
PY
