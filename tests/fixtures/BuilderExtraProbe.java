public class BuilderExtraProbe {
    static void units(CharSequence value) {
        for (int i = 0; i < value.length(); i++) {
            System.out.println((int) value.charAt(i));
        }
    }

    static void decimals() {
        double[] inputs = {0, -0.0, 0.001, -0.01, 0.000999, 0.1, -0.875, 1.25, -110,
                100.001, 99.999999, -9999999.999999, 10000000, 1.0000000000000002,
                Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY};
        for (int capacity : new int[]{0, 15, 16, 64}) {
            for (double x : inputs) {
                StringBuilder builder = new StringBuilder(capacity);
                builder.append('[').append(x).append(']');
                StringBuffer buffer = new StringBuffer(capacity);
                buffer.append('[').append((float)x).append(']');
                System.out.println(builder.toString() + BuilderModernProbe.capacity(builder.capacity())
                        + "/" + buffer.toString() + BuilderModernProbe.capacity(buffer.capacity()));
            }
        }
        // Vary the number of leading zeros, decimal places and integer digits.
        for (int scale = 1; scale <= 1000000; scale *= 10) {
            StringBuilder line = new StringBuilder(1600);
            for (int i = -620; i <= 620; i += 13)
                line.append(i / (double)scale).append(',');
            System.out.println(line.toString());
        }
    }

    static void mixedAppends() {
        int[] values = {Integer.MIN_VALUE, -1000000000, -100000, -10, -1, 0, 9, 10,
                99, 100, 999, 1000, 9999, 10000, 99999, 100000, 999999, 1000000,
                9999999, 10000000, 99999999, 100000000, 999999999, 1000000000, Integer.MAX_VALUE};
        String[] texts = {null, "", "a", "é", "あ", "\ud83d\ude00", "\ud800",
                "01234567890123456789012345678901", "012345678901234567890123456789012"};
        for (int capacity : new int[]{0, 4, 5, 11, 64}) {
            StringBuilder full = new StringBuilder(capacity);
            full.setLength(capacity);
            full.append('あ');
            System.out.println(BuilderModernProbe.growth(full.capacity()) + ":" + full.length());
            for (int i = 0; i < values.length; i++) {
                int x = values[i];
                String suffix = texts[i % texts.length];
                StringBuilder builder = new StringBuilder(capacity);
                builder.append(x).append(x < 0).append(suffix).append(false).append(x);
                StringBuffer buffer = new StringBuffer(capacity);
                buffer.append(x).append(x < 0).append(suffix).append(false).append(x);
                System.out.println(BuilderModernProbe.growth(builder.capacity()) + ":" + builder.toString().hashCode());
                System.out.println(BuilderModernProbe.growth(buffer.capacity()) + ":" + buffer.toString().hashCode());
                System.out.println("pair=" + x + "," + (-x));
            }
        }
    }

    public static void main(String[] args) {
        mixedAppends();
        decimals();
        StringBuffer b = new StringBuffer(0);
        b.ensureCapacity(-1);
        b.ensureCapacity(7);
        System.out.println(b.capacity());
        b.append("a\ud83d\ude00b");
        System.out.println(b.codePointAt(1));
        System.out.println(b.codePointBefore(3));
        System.out.println(b.codePointCount(1, 4));
        System.out.println(b.offsetByCodePoints(4, -2));
        char[] part = new char[3];
        b.getChars(1, 4, part, 0);
        System.out.println(new String(part));
        b.trimToSize();
        System.out.println(b.capacity());
        System.out.println(b.reverse() == b);
        System.out.println(b.toString());
        System.out.println(b.append(b).toString());
        StringBuilder s = new StringBuilder();
        s.ensureCapacity(42);
        System.out.println(s.capacity());
        s.insert(0, (Object) null).insert(1, 23).insert(0, true).insert(2, 123L)
                .insert(3, 12.5f).insert(1, -2.25).insert(0, part).insert(0, part, 2, 1)
                .insert(0, (CharSequence) b, 1, 3).insert(1, (CharSequence) null)
                .append(b).append((StringBuffer)null);
        System.out.println(s.toString().equals(both(b, part)));
        s.trimToSize();
        System.out.println(s.length() == s.capacity());
        units(new StringBuilder("\udc00\ud83d\ude00x\ud800").reverse());
        System.out.println(new StringBuffer().reverse().length());
        System.out.println(new StringBuilder("A").reverse().toString());
        System.out.println(new StringBuilder().append(b).codePointAt(1));
        try { b.insert(0, part, -1, 1); } catch (IndexOutOfBoundsException e) { System.out.println("array"); }
        try { s.insert(0, (CharSequence) b, 3, 1); } catch (IndexOutOfBoundsException e) { System.out.println("slice"); }
        BuilderModernProbe.run();
    }

    static String both(StringBuffer b, char[] part) {
        return new StringBuffer().insert(0, (Object) null).insert(1, 23).insert(0, true).insert(2, 123L)
                .insert(3, 12.5f).insert(1, -2.25).insert(0, part).insert(0, part, 2, 1)
                .insert(0, (CharSequence) b, 1, 3).insert(1, (CharSequence) null)
                .append(b).append((StringBuffer)null).toString();
    }
}
