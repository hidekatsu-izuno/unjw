import java.util.Arrays;

public class OpenJdkArrayRangeProbe {
    static void bounds(Runnable action) {
        try {
            action.run();
            throw new AssertionError("invalid start accepted");
        } catch (ArrayIndexOutOfBoundsException expected) {
        }
    }

    public static void main(String[] args) {
        int min = Integer.MIN_VALUE, max = Integer.MAX_VALUE;
        bounds(() -> Arrays.copyOfRange(new int[10], min, 10));
        bounds(() -> Arrays.copyOfRange(new int[0], min, max));
        bounds(() -> Arrays.copyOfRange(new String[0], min, 0));
        bounds(() -> Arrays.copyOfRange(new String[0], min, max, Object[].class));
        bounds(() -> Arrays.copyOfRange(new byte[1], -1, 1));
        bounds(() -> Arrays.copyOfRange(new long[1], 2, 2));
        try {
            Arrays.copyOfRange(new double[1], max, min);
            throw new AssertionError("reversed range accepted");
        } catch (IllegalArgumentException expected) {
        }
        if (!Arrays.equals(Arrays.copyOfRange(new int[]{1, 2}, 1, 4), new int[]{2, 0, 0}))
            throw new AssertionError("padding");
        System.out.println("JDK-6530897 PASS");
    }
}
