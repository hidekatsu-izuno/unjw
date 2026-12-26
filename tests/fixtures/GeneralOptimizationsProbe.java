import java.math.BigDecimal;
import java.math.RoundingMode;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class GeneralOptimizationsProbe {
    interface Transform { int run(int n); }
    static final class Shift implements Transform { public int run(int n) { return n + 7; } }
    static final class Scale implements Transform { public int run(int n) { return n / 3; } }
    static final class Clamp implements Transform { public int run(int n) { return Math.min(n, 6); } }
    static class Base implements Transform { public int run(int n) { return n - 5; } }
    static class Derived extends Base { public int run(int n) { return n * 13; } }

    static long halfEven(int start, int count) {
        BigDecimal weight = new BigDecimal("-0.125");
        BigDecimal result = BigDecimal.ZERO;
        for (int i = 0; i < count; i++) {
            BigDecimal part = BigDecimal.valueOf((long) (start + i), 3);
            result = result.subtract(part.multiply(weight).setScale(3, RoundingMode.HALF_EVEN));
        }
        return result.scaleByPowerOfTen(3).longValueExact();
    }

    static long rounding(int n) {
        BigDecimal a = BigDecimal.valueOf(n, 1);
        long r = 0;
        for (int k = 0; k < 2; k++) {
            r = r * 31 + a.setScale(0, RoundingMode.UP).longValueExact();
            r = r * 31 + a.setScale(0, RoundingMode.DOWN).longValueExact();
            r = r * 31 + a.setScale(0, RoundingMode.CEILING).longValueExact();
            r = r * 31 + a.setScale(0, RoundingMode.FLOOR).longValueExact();
            r = r * 31 + a.setScale(0, RoundingMode.HALF_UP).longValueExact();
            r = r * 31 + a.setScale(0, RoundingMode.HALF_DOWN).longValueExact();
            r = r * 31 + a.setScale(0, RoundingMode.HALF_EVEN).longValueExact();
        }
        return r;
    }

    static long exact(int n) {
        BigDecimal a = BigDecimal.valueOf(n, 1);
        if (n < 0) return a.longValueExact();
        return a.setScale(0, RoundingMode.UNNECESSARY).longValueExact();
    }

    static long wide(int n) {
        BigDecimal a = BigDecimal.valueOf(Long.MAX_VALUE);
        for (int i = 0; i < n; i++) a = a.add(BigDecimal.ONE);
        return a.subtract(BigDecimal.valueOf(n)).longValueExact();
    }

    static long scaled(int n) {
        BigDecimal factor = new BigDecimal("10.5");
        if (n == 0) return 0;
        return BigDecimal.valueOf(n).multiply(factor).movePointRight(1).longValueExact();
    }

    static void text(String input) {
        byte[] utf8 = input.getBytes(StandardCharsets.UTF_8);
        String copy = new String(utf8, StandardCharsets.UTF_8);
        System.out.println(input.equals(copy));
        System.out.println((input + "x").equals(input + "y"));
        System.out.println(("x" + input).equals("y" + input));
        System.out.println(utf8.length + " " + Arrays.hashCode(utf8) + " " + copy.hashCode());
    }

    static void check(List<Object> values) {
        for (Object value : values) {
            try {
                Shift op = (Shift) value;
                System.out.println(op == null ? 0 : op.run(2));
            } catch (ClassCastException e) {
                System.out.println("wrong class");
            }
        }
    }

    static final class Link {
        final int key;
        final Link child;
        Link(int key, Link child) { this.key = key; this.child = child; }
    }

    private static Link chain(int x, int remaining) {
        if (remaining == 0) return new Link(x ^ 17, null);
        return new Link(x + 7, chain(x * 31, remaining - 1));
    }

    private static int summarize(Link x) {
        if (x.child == null) return 13 + x.key;
        return summarize(x.child) * 5 ^ x.key;
    }

    private static int once(int n) {
        return summarize(chain(19, n));
    }

    private static int twice(int n) {
        Link temp = chain(13, n);
        return summarize(temp) + summarize(temp);
    }

    static final class Pair {
        final int key, delta;
        Pair(int k, int d) { key = k; delta = d; }
    }

    static long aggregate(int capacity, int n) {
        List<Pair> pairs = new ArrayList<>(capacity);
        for (int k = 0; k < n; k++) pairs.add(new Pair(k % 5, 7 - k));
        long[] bins = new long[5];
        for (Pair p : pairs) bins[p.key] += p.delta;
        long sum = 0;
        for (long x : bins) sum = sum * 7 + x;
        return sum + pairs.get(n-1).delta;
    }

    static int fillAndSum(int count, int skip) {
        int[] data = new int[1024];
        int sum = 0;
        for (int k = 0; k < count; k++) {
            if (k == skip) continue;
            data[k] = k * 19;
        }
        for (int k = 0; k < count; k++) {
            if (k > 1000) break;
            sum += data[k];
        }
        return sum;
    }

    static int init(int[] a, int from, int weight) {
        try {
            for (int k = from; k < a.length; k++) a[k] = (k + 7) * weight;
            return a[a.length - 1];
        } catch (NullPointerException ex) {
            return -1;
        } catch (ArrayIndexOutOfBoundsException ex) {
            return -2;
        }
    }

    static long arrays(int step, int stop) {
        int[] table = new int[1025];
        boolean[] flags = new boolean[1025];
        for (int i = 1; i < stop; i += step) flags[i] = true;
        long sum = 0, count = 0;
        for (int i = 0; i < stop; i++) {
            if (flags[i]) {
                sum += i;
                count++;
            }
        }
        for (int i = 1; i < stop; i++) table[i] = table[i-1] + i;
        return sum * 17 + count + table[stop-1];
    }

    public static void main(String[] args) {
        for (int n : new int[]{0, 1, 2, 3, 4, 5, 1024})
            System.out.println(fillAndSum(n, 2));
        System.out.println(init(null, 0, 3));
        for (int start : new int[]{-1, 0, 1, 100, 999})
            System.out.println(init(new int[100], start, 9));
        for (int depth : new int[]{0, 1, 7, 32, 64}) {
            System.out.println(once(depth));
            System.out.println(twice(depth));
        }
        System.out.println(aggregate(64, 49));
        System.out.println(aggregate(1, 49));
        String mixed = "A🚆B" + (char)0xd800 + "X" + (char)0xdc00;
        for (int k = 0; k < mixed.length(); k++) System.out.println(mixed.codePointAt(k));
        try { System.out.println(mixed.codePointAt(-1)); }
        catch (IndexOutOfBoundsException expected) { System.out.println("index"); }
        for (int step : new int[]{1, 2, 7, 123}) {
            for (int stop : new int[]{5, 8, 31, 1025}) System.out.println(arrays(step, stop));
        }
        try { System.out.println(arrays(3, 1026)); }
        catch (ArrayIndexOutOfBoundsException expected) { System.out.println("bounds"); }
        for (int n = -35; n <= 35; n++) {
            System.out.println(halfEven(n, 11));
            System.out.println(rounding(n));
            try { System.out.println(exact(n)); }
            catch (ArithmeticException e) { System.out.println("fractional"); }
        }
        System.out.println(wide(7));
        System.out.println(scaled(Integer.MIN_VALUE));
        System.out.println(scaled(41));
        List<Object> values = new ArrayList<>();
        values.add(new Shift());
        values.add(null);
        values.add(new Base());
        values.add(new Shift());
        check(values);
        Transform[] ops = {new Shift(), new Derived(), new Base(), new Scale(), new Clamp()};
        for (Transform op : ops) {
            System.out.println(op.run(12));
            System.out.println(op.run(Integer.MIN_VALUE));
        }
        System.out.println(new StringBuilder(128).append("A東京🚆Ω").append(17).toString());
        Iterator<Object> it = values.iterator();
        values.add("mutated");
        try { it.next(); }
        catch (ConcurrentModificationException e) { System.out.println("fail fast"); }
        ListIterator<Object> li = values.listIterator();
        while (li.hasNext()) {
            if (li.next() == null) li.remove();
        }
        System.out.println(li.previous());
        for (int n : new int[]{4095, 4096, 4097, 32768}) {
            text("a".repeat(n));
            text("\uFEFF\u0000Ω猫🎺".repeat(n));
            text("b".repeat(n) + "\uD800!");
            text("\uDC00" + "x".repeat(n));
            byte[] invalid = new byte[n];
            for (int[] bad : new int[][]{{0xc0,0x80},{0xed,0xa0,0x80},{0xf4,0x90,0x80,0x80},{0xf8,0x88,0x80,0x80,0x80}}) {
                for (int i=0; i<bad.length; i++) invalid[i]=(byte)bad[i];
                System.out.println(new String(invalid, StandardCharsets.UTF_8).hashCode());
            }
            Arrays.fill(invalid, (byte)0);
            invalid[n - 1] = (byte) 0xe1;
            System.out.println(new String(invalid, StandardCharsets.UTF_8).hashCode());
        }
    }
}
