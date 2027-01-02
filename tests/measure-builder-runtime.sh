#!/usr/bin/env bash
# Independent Wasmtime modules, using Binaryen's text format (tested with 130).
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cat >"$dir/Pairs.java" <<'JAVA'
public class Pairs {
    static String pair(String a, String b) {
        return new StringBuilder().append(a).append(b).toString();
    }
    public static int run(int n) {
        int sum = 0;
        for (int i = 0; i < n; i++)
            sum = 31 * sum + pair((i & 1) == 0 ? "abc" : null, (i & 2) == 0 ? "前" : "").hashCode();
        return sum;
    }
    public static void main(String[] args) {
        System.out.println(run(Integer.parseInt(args[0])));
    }
}
JAVA
javac --release 8 -Xlint:-options "$dir/Pairs.java"
jar cfe "$dir/pairs.jar" Pairs -C "$dir" Pairs.class
for n in 0 1 2 3 4 1000; do
    result=$("${UNJW_REFERENCE_JAVA:-java}" -jar "$dir/pairs.jar" "$n")
    printf '%s %s\n' "$n" "$result"
done >"$dir/expected"
"$cli" wasm --java-version 25 --entry 'Pairs.run(I)I' "$dir/pairs.jar" -o "$dir/app.wasm"
flags=(--all-features --disable-custom-descriptors)
wasm-dis "${flags[@]}" "$dir/app.wasm" -o "$dir/app.wat"
python3 - "$dir" <<'PY'
from pathlib import Path
import re
import sys

base = Path(sys.argv[1])
src = (base / 'app.wat').read_text()
types = src[:src.index(' (import ')]
tag, = re.findall(r'^ \(tag .*$', src, re.M)
functions = re.findall(r'^ \(func .*?^ \)\n', src, re.M | re.S)
# Require a unique matching body in this fixture. Preserve every type group
# identically on both sides of the WasmGC boundary.
join, = [f for f in functions if f.count('(array.copy ') == 2
         and f.count('(i64.extend_i32_u') == 2 and '(param $1 eqref) (result eqref)' in f]
hashcode, = [f for f in functions if '(array.get_u ' in f and '(i32.const 31)' in f]
chars = re.search(r'array.copy (\$\d+)', join)[1]
string = re.search(r'struct.new (\$\d+)', join)[1]
constants = re.findall(r'\(call (\$\d+)\s+\(i32.const (\d+)\)\s*\)', join)
assert len(constants) == 2 and constants[0] == constants[1]
# Only the fixed "null" conversion belongs in the runtime. Keep the
# application's literal table and all other constants in the guest.
helper = f''' (data $text "n\\00u\\00l\\00l\\00")
 (global $null (mut eqref) (ref.null none))
 (func {constants[0][0]} (param i32) (result eqref)
  (if (ref.is_null (global.get $null))
   (then (global.set $null (struct.new {string}
      (array.new_data {chars} $text (i32.const 0) (i32.const 4))))))
  (global.get $null))
'''
for shared in [0, 1]:
    runtime = types + tag + '\n (export "error" (tag $tag$0))\n'
    imports = ' (import "pool" "error" (tag $tag$0 (param eqref)))\n'
    guest = src[len(types):].replace(tag, '')
    moved = [('hash', hashcode)]
    if shared:
        runtime += helper
        moved.append(('join', join))
    for name, body in moved:
        header = body.splitlines()[0].strip()
        runtime += body + f' (export "{name}" (func {header.split()[1]}))\n'
        imports += f' (import "pool" "{name}" {header}))\n'
        guest = guest.replace(body, '')
    (base / f'pool{shared}.wat').write_text(runtime + ')\n')
    (base / f'guest{shared}.wat').write_text(types + imports + guest)
PY
for file in pool0 pool1 guest0 guest1; do
    wasm-as "${flags[@]}" "$dir/$file.wat" -o "$dir/$file.wasm"
done
cargo run --locked --example measure_join -- "$dir"
