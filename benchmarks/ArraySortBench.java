import java.util.Arrays;

/** Time the public call, including both copies across the host boundary. */
public final class ArraySortBench {
    static void report(String type, int n, boolean explicit, long elapsed, int hash) {
        System.out.println(type + " " + n + " " + explicit + " " + elapsed + " " + hash);
    }

    static void measure(int n, boolean explicit, int seed) {
        short[] s = new short[n];
        char[] c = new char[n];
        int[] a = new int[n];
        long[] l = new long[n];
        float[] f = new float[n];
        double[] d = new double[n];
        for (int i = 0; i < n; i++) {
            seed = seed * 1664525 + 1013904223;
            s[i] = (short)seed;
            c[i] = (char)seed;
            a[i] = seed;
            l[i] = ((long)seed << 32) | i;
            f[i] = seed;
            d[i] = seed;
        }
        long start = System.nanoTime();
        if (explicit) Arrays.parallelSort(s); else Arrays.sort(s);
        report("short", n, explicit, System.nanoTime() - start, Arrays.hashCode(s));
        start = System.nanoTime();
        if (explicit) Arrays.parallelSort(c); else Arrays.sort(c);
        report("char", n, explicit, System.nanoTime() - start, Arrays.hashCode(c));
        start = System.nanoTime();
        if (explicit) Arrays.parallelSort(a); else Arrays.sort(a);
        report("int", n, explicit, System.nanoTime() - start, Arrays.hashCode(a));
        start = System.nanoTime();
        if (explicit) Arrays.parallelSort(l); else Arrays.sort(l);
        report("long", n, explicit, System.nanoTime() - start, Arrays.hashCode(l));
        start = System.nanoTime();
        if (explicit) Arrays.parallelSort(f); else Arrays.sort(f);
        report("float", n, explicit, System.nanoTime() - start, Arrays.hashCode(f));
        start = System.nanoTime();
        if (explicit) Arrays.parallelSort(d); else Arrays.sort(d);
        report("double", n, explicit, System.nanoTime() - start, Arrays.hashCode(d));
    }

    public static void main(String[] args) {
        int rounds = Integer.parseInt(args[0]);
        for (int n : new int[]{1 << 18, 1 << 19, 1 << 20}) {
            for (int i = 0; i < rounds; i++) {
                // At each crossover, then at twice the ordinary crossover.
                measure(n, n == (1 << 18), 19 + i);
            }
        }
    }
}
