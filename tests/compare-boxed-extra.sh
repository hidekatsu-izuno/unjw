#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- 25 8; fi
for release in "$@"; do
    {
        echo 'class ModernBoxed { static void run() throws Exception {'
        if (( release >= 11 )); then
            cat <<'JAVA'
        System.out.println(Integer.parseUnsignedInt(new StringBuilder("!4294967295?"), 1, 11, 10));
        System.out.println(Long.parseUnsignedLong("xFFFFFFFFFFFFFFFFz", 1, 17, 16));
        try { Integer.parseUnsignedInt("1", 2, 1, 10); }
        catch (IndexOutOfBoundsException expected) { System.out.println("index"); }
        try { Long.parseUnsignedLong("x-1", 1, 3, 10); }
        catch (NumberFormatException expected) { System.out.println("negative"); }
JAVA
        fi
        if (( release >= 17 )); then
            cat <<'JAVA'
        java.lang.invoke.MethodHandles.Lookup lookup = java.lang.invoke.MethodHandles.lookup();
        for (int x : new int[]{-32768, -128, -1, 0, 127, 32767}) {
            java.lang.constant.DynamicConstantDesc<Short> s = Short.valueOf((short)x).describeConstable().get();
            java.lang.constant.DynamicConstantDesc<Byte> b = Byte.valueOf((byte)x).describeConstable().get();
            System.out.println(s.bootstrapArgs()[0]);
            System.out.println(s.resolveConstantDesc(lookup));
            System.out.println(b.bootstrapArgsList().get(0));
            System.out.println(b.resolveConstantDesc(lookup));
        }
        System.out.println(Boolean.TRUE.describeConstable().get() == java.lang.constant.ConstantDescs.TRUE);
        System.out.println(Boolean.FALSE.describeConstable().get().resolveConstantDesc(lookup));
JAVA
        fi
        if (( release >= 21 )); then
            cat <<'JAVA'
        for (long mask : new long[]{0, 1, -1, 0xaaaa5555L, 0x8000000000000031L}) {
            long x = 0xa11cbb40ff123041L;
            System.out.println(Integer.compress((int)x, (int)mask));
            System.out.println(Integer.expand((int)x, (int)mask));
            System.out.println(Long.compress(x, mask));
            System.out.println(Long.expand(x, mask));
        }
        long digest = 0;
        for (int i = 0; i < 65536; i++) {
            float v = Float.float16ToFloat((short)i);
            digest = 31 * digest + Float.floatToIntBits(v);
            if (!Float.isNaN(v) && Float.floatToFloat16(v) != (short)i) throw new AssertionError(i);
        }
        System.out.println(digest);
        for (float f : new float[]{0x1.0p-25f, 0x1.000002p-25f, 0x1.002p0f, 0x1.006p0f,
                65504, 65519, -65520, Float.NaN, Float.POSITIVE_INFINITY}) {
            System.out.println(Float.floatToFloat16(f));
        }
JAVA
        fi
        echo '} }'
    } > "$work/ModernBoxed.java"
    javac --release "$release" -Xlint:-options -d "$work" tests/fixtures/BoxedExtraProbe.java "$work/ModernBoxed.java"
    jar cfe "$work/app.jar" BoxedExtraProbe -C "$work" BoxedExtraProbe.class -C "$work" ModernBoxed.class
    java -jar "$work/app.jar" > "$work/ref"
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out" || { cat "$work/out"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS boxed primitive methods (Java $release)"
done
