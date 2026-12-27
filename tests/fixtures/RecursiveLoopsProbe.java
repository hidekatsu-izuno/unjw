import java.util.Arrays;

public class RecursiveLoopsProbe {
    static int initialized;
    static final int initial = descend(5, 3);

    private static int descend(int n, int x) {
        initialized++;
        if (n == 0) return x;
        return descend(n - 1, 5 * x - 3) + n;
    }

    private static int recursiveSum(int n, int x) {
        if (n == 0) return x * 3 + 1;
        return recursiveSum(n - 1, x + 7) - recursiveSum(n - 1, x - 3) + x;
    }

    private static int fail(int depth) {
        if (depth == 0) throw new IllegalArgumentException("leaf");
        return fail(depth - 1) + 1;
    }

    private static long scan(int n, int from, int end, int step, byte value) {
        byte[] a = new byte[n];
        for (int j = from; j < end; j += step) a[j] = value;
        long positions = -1;
        for (int i = from; i < end; i++) {
            if (a[i] != 0) positions += i;
        }
        return positions;
    }

    private static long holes(int n, int first, int last, int stride) {
        boolean[] seen = new boolean[n];
        for (int j = first; j <= last; j += stride) seen[j] = true;
        long missing = 7;
        for (int j = first; j <= last; j++) {
            if (!seen[j]) missing++;
        }
        return missing;
    }

    private static String mixed(int n, int step) {
        boolean[] selected = new boolean[n];
        for (int i = 0; i < n; i += step) selected[i] = true;
        int count = Integer.MAX_VALUE, low = Integer.MAX_VALUE;
        long positions = 0;
        for (int i = 0; i < n; i++) {
            if (selected[i]) {
                count++;
                low += i;
                positions += i;
            }
        }
        return count + "/" + low + "/" + positions;
    }

    private static String range(byte[] values, int first, int end) {
        int count = Integer.MAX_VALUE;
        long positions = Long.MAX_VALUE;
        int i = first;
        try {
            for (; i < end; i++) {
                if (values[i] == 0) {
                    count++;
                    positions += i;
                }
            }
            return "ok/" + i + "/" + count + "/" + positions;
        } catch (ArrayIndexOutOfBoundsException ex) {
            return "bounds/" + i + "/" + count + "/" + positions;
        }
    }

    private static int expanding(int n) {
        byte[] flags = new byte[n + 2];
        flags[0] = flags[n] = 1;
        for (int i = 0; i < n; i++) if (flags[i] != 0) n++;
        return n;
    }

    private static int write(byte[] bytes, int first, int limit, int stride) {
        int j = first;
        for (; j < limit; j += stride) bytes[j] = -3;
        return j;
    }

    private static void partial(int first, int limit, int stride) {
        byte[] bytes = new byte[24];
        try {
            System.out.print(write(bytes, first, limit, stride) + " ");
        } catch (ArrayIndexOutOfBoundsException ex) {
            System.out.print("bounds ");
        }
        System.out.println(Arrays.toString(bytes));
    }

    public static void main(String[] args) {
        System.out.println(recursiveSum(7, 3));
        System.out.println(initial + "/" + initialized + "/" + descend(12, -14) + "/" + initialized);
        try {
            System.out.println(fail(4));
        } catch (IllegalArgumentException ex) {
            for (StackTraceElement e : ex.getStackTrace())
                if (e.getClassName().equals(RecursiveLoopsProbe.class.getName()))
                    System.out.println(e.getMethodName() + " " + e.getLineNumber());
        }
        for (int n : new int[]{0, 1, 7, 8, 9, 15, 16, 17, 31, 102, 8193}) {
            for (int step : new int[]{1, 2, 3, 5, 18, 1000000000}) {
                System.out.println(scan(n, 0, n, step, (byte) -9));
                System.out.println(scan(n, 1, n, step, (byte) 0));
                System.out.println(mixed(n, step));
                System.out.println(holes(n, 0, n - 1, step));
            }
        }
        for (int n : new int[]{4095, 4096, 4103, 32767, 32768, 32769, 65535, 65536, 65537, 131091}) {
            for (byte b : new byte[]{0, 1, 127, -128, -1}) {
                System.out.println(scan(n, 3, n, 5, b));
            }
            System.out.println(holes(n, 2, n - 1, 7));
            System.out.println(mixed(n, 3));
            System.out.println(mixed(n, 1));
            System.out.println(scan(n, 0, n, 1, (byte) -128));
        }
        byte[] data = new byte[131101];
        for (int i = 0; i < data.length; i++) data[i] = (byte) ((i % 7 == 0) ? -1 : 0);
        for (int start : new int[]{0, 1, 3, 511, 65537}) {
            for (int length : new int[]{-1, 0, 1023, 1024, 1025, 4095, 4096, 4097, 65535, 65536, 65537}) {
                System.out.println(range(data, start, start + length));
            }
        }
        System.out.println(range(data, -1, 4096));
        System.out.println(range(data, 1, data.length + 1));
        System.out.println(range(null, 0, 0));
        System.out.println(write(null, 3, 3, 1));
        try {
            write(null, 3, 50000, 2);
            throw new AssertionError("missing null check");
        } catch (NullPointerException ex) {
            System.out.println(ex.getStackTrace()[0].getMethodName());
        }
        for (int stride : new int[]{1, 2, 3, 17}) {
            for (int delta : new int[]{-1, 0, 1}) {
                int bound = 7 + 8192 * stride + delta;
                byte[] bytes = new byte[bound + 64];
                Arrays.fill(bytes, (byte) 13);
                int next = write(bytes, 7, bound, stride);
                System.out.println(next + ":" + Arrays.hashCode(bytes));
            }
        }
        System.out.println(expanding(32));
        partial(0, 24, 3);
        partial(1, 24, 2);
        partial(-1, 23, 3);
        partial(1, 25, 1);
        partial(0, 28, 3);
        partial(9, 2, 0);
        partial(5, 19, -1);
        partial(4, 20, Integer.MAX_VALUE);
    }
}
