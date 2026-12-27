// Compare a count and an index sum over the same non-aligned subrange.
// A nonzero last byte leaves the result unchanged across the 1024 cutoff.
import java.util.Arrays;

public final class ByteFilterBench {
    static long scan(byte[] flags, int start, int end) {
        int count = 0;
        long sum = 0;
        for (int i = start; i < end; i++) {
            if (flags[i] == 0) {
                count++;
                sum += i;
            }
        }
        return sum + 31L * count;
    }

    public static void main(String[] args) {
        for (int length : new int[] {511, 512, 1023, 1024, 1025, 4095, 4096, 8193, 50000, 65535, 65536, 65537, 524288}) {
            int start = 3;
            byte[] flags = new byte[length + start + 1];
            for (int i = 0; i < flags.length; i++) flags[i] = (byte) ((i * 17 % 23) < 7 ? 0 : -1);
            flags[start + length - 1] = 1;
            if (length == 1024) flags[start + 1022] = 1;
            int reps = 4194304 / length;
            long result = 0;
            long[] times = new long[9];
            for (int trial = -5; trial < times.length; trial++) {
                long t = System.nanoTime();
                for (int r = 0; r < reps; r++) {
                    flags[start] = (byte) (r & 1);
                    result += scan(flags, start, start + length);
                }
                long elapsed = System.nanoTime() - t;
                if (trial >= 0) times[trial] = elapsed / reps;
            }
            Arrays.sort(times);
            System.out.println(length + " " + result + " " + times[times.length / 2]);
        }
    }
}
