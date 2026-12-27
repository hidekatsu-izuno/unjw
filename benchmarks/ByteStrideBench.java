import java.util.Arrays;

// Adjacent end bounds select the same indices when stride > 1. At the
// crossover this compares both paths without changing generated code.
public final class ByteStrideBench {
    private static int fill(byte[] data, int end, int step, byte value) {
        int i = 3;
        for (; i < end; i += step) data[i] = value;
        return i;
    }

    public static void main(String[] args) {
        for (int step : new int[] {2, 3, 4, 5, 6, 7, 8, 16, 24, 32, 48, 64, 128, 256}) {
            for (int count : new int[] {1024, 2048, 4096, 8192, 16384, 32768, 65536}) {
                if (step > 16 && count > 16384) continue;
                int stop = 3 + count * step;
                byte[] data = new byte[stop + 8];
                Arrays.fill(data, (byte) 73);
                long[][] times = new long[2][7];
                int reps = 1048576 / count;
                for (int trial = -3; trial < 7; trial++) {
                    for (int k = 0; k < 2; k++) {
                        int delta = k ^ (trial & 1);
                        int end = stop - delta;
                        long start = System.nanoTime();
                        for (int r = 0; r < reps; r++) {
                            if (fill(data, end, step, (byte) r) != stop) throw new AssertionError();
                        }
                        long duration = System.nanoTime() - start;
                        if (trial >= 0) times[delta][trial] = duration;
                    }
                }
                Arrays.sort(times[0]);
                Arrays.sort(times[1]);
                System.out.println(step + " " + count + " " + Arrays.hashCode(data)
                        + " " + times[1][3] / reps + " " + times[0][3] / reps);
            }
        }
    }
}
