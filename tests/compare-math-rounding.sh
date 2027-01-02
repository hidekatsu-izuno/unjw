#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- 25 8; fi
for release in "$@"; do
    {
        echo 'class Modern extends MathRoundingProbe { static void integer(int x, int y) {'
        if (( release >= 9 )); then
            echo 'System.out.println(StrictMath.multiplyFull(x, y));'
        fi
        if (( release >= 18 )); then
            echo 'System.out.println(StrictMath.ceilDiv(x, y)); System.out.println(Math.ceilMod(x, y));'
        fi
        echo '} static void wide(long x, long y) {'
        if (( release >= 9 )); then
            echo 'System.out.println(Math.floorDiv(x, -3)); System.out.println(StrictMath.floorMod(x, 3));'
        fi
        if (( release >= 18 )); then
            echo 'System.out.println(Math.ceilDiv(x, y)); System.out.println(StrictMath.ceilMod(x, y));'
            echo 'System.out.println(StrictMath.ceilDiv(x, -3)); System.out.println(Math.ceilMod(x, 3));'
        fi
        echo '} static void check() {'
        if (( release >= 21 )); then
            cat <<'JAVA'
            System.out.println(Math.clamp(Long.MAX_VALUE, -2, 8));
            System.out.println(StrictMath.clamp(Long.MIN_VALUE, -2L, 8L));
            bits(StrictMath.clamp(-0.0, 0.0, 4.0));
            bits(Math.clamp(1.0f, -2.0f, -0.0f));
            bits(Math.clamp(Double.NaN, 1, 2));
            try { Math.clamp(3.0, 0.0, -0.0); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
            try { StrictMath.clamp(2, 5, -3); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
            try { Math.clamp(3f, Float.NaN, 1f); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
            try { Math.ceilDivExact(Integer.MIN_VALUE, -1); } catch (ArithmeticException e) { System.out.println(e.getMessage()); }
JAVA
        fi
        echo '} }'
    } > "$work/Modern.java"
    javac --release "$release" -Xlint:-options -d "$work/classes" tests/fixtures/MathRoundingProbe.java "$work/Modern.java"
    jar cfe "$work/app.jar" MathRoundingProbe -C "$work/classes" .
    "${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" > "$work/ref"
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out"
    # HotSpot can intrinsify Math.cbrt. Check its one-ulp contract by
    # cubing exact rational bounds. StrictMath still compares bit for bit.
    python3 - "$work/ref" "$work/out" <<'PY'
import math, struct, sys
from fractions import Fraction

def number(bits):
    return struct.unpack(">d", struct.pack(">q", int(bits)))[0]

for path in sys.argv[1:]:
    with open(path) as source, open(path + ".checked", "w") as output:
        for line in source:
            if line.startswith("cbrt "):
                _, arg, result = line.split()
                x = number(arg)
                y = Fraction(number(result))
                exponent = (math.frexp(x)[1] - 1) // 3
                ulp = Fraction(2) ** (exponent - 52)
                if not (y - ulp) ** 3 <= Fraction(x) <= (y + ulp) ** 3:
                    raise SystemExit(f"{path}: Math.cbrt({x}) = {float(y)} exceeds one ulp")
                line = f"cbrt {arg} ok\n"
            output.write(line)
PY
    diff -u "$work/ref.checked" "$work/out.checked"
    echo "PASS Math and StrictMath rounding (Java $release)"
done
