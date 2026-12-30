import java.util.Arrays;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

// reset(text) forces a fresh input transfer. reset() allows backing reuse.
public class RegexTransferBench {
    private static final Pattern ASCII = Pattern.compile("id=([0-9]+)");

    static void measure(String kind, String text, boolean fresh) {
        Matcher m = ASCII.matcher(text);
        long[] times = new long[9];
        int n = text.length();
        int repetitions = n < 1024 ? 500 : n < 8192 ? 80 : 12;
        int sum = 0;
        for (int round = -3; round < times.length; round++) {
            long start = System.nanoTime();
            for (int j = 0; j < repetitions; j++) {
                if (fresh) m.reset(text);
                else m.reset();
                if (m.find()) sum += m.end();
            }
            if (round >= 0) times[round] = (System.nanoTime() - start) / repetitions;
        }
        if (sum != n * repetitions * (times.length + 3)) throw new AssertionError(kind);
        Arrays.sort(times);
        System.out.println(kind + " " + n + " " + (fresh ? "fresh" : "reuse") + " " + times[4]);
    }

    // Each successful find() advances by only a few characters. Transferring
    // the complete input for each step should not dominate this loop.
    static void literal(int n, char unit, int count) {
        String text = (unit + "ab").repeat(count) + "z".repeat(n - 3 * count);
        Matcher matcher = Pattern.compile(String.valueOf(unit)).matcher(text);
        long[] times = new long[9];
        int expected = count * (3 * count - 1) / 2;
        for (int round = -3; round < times.length; round++) {
            matcher.reset();
            int sum = 0;
            long start = System.nanoTime();
            for (int i = 0; i < count; i++) {
                if (!matcher.find()) throw new AssertionError(i);
                sum += matcher.end();
            }
            if (round >= 0) times[round] = System.nanoTime() - start;
            if (sum != expected || matcher.find() || !matcher.hitEnd()) throw new AssertionError(sum);
        }
        Arrays.sort(times);
        System.out.println("literal " + n + " " + (int) unit + " " + count + " " + times[4]);
    }

    // Time the search loop separately from the final append. The target
    // is preallocated so its capacity growth does not hide input copies.
    static void segments(int n, String expression) {
        int count = 32;
        String sample = "id=42;".repeat(count);
        String input = sample + "猫".repeat(n - sample.length());
        Matcher matcher = Pattern.compile(expression).matcher(input);
        StringBuilder result = new StringBuilder(n);
        long[] steps = new long[9], tails = new long[9];
        for (int round = -3; round < steps.length; round++) {
            matcher.reset();
            result.setLength(0);
            long start = System.nanoTime();
            for (int i = 0; i < count; i++) {
                if (!matcher.find()) throw new AssertionError(i);
                matcher.appendReplacement(result, "$0");
            }
            long split = System.nanoTime();
            if (matcher.appendTail(result) != result) throw new AssertionError();
            long end = System.nanoTime();
            if (round >= 0) {
                steps[round] = split - start;
                tails[round] = end - split;
            }
            if (!result.toString().equals(input) || matcher.find()) throw new AssertionError();
        }
        Arrays.sort(steps);
        Arrays.sort(tails);
        System.out.println("segments " + n + " " + expression + " " + steps[4] + " " + tails[4]);
    }

    public static void main(String[] args) {
        if (args.length != 0 && args[0].equals("segments")) {
            for (int n : new int[]{65536, 65537, 262144}) {
                segments(n, "id=42");
                segments(n, "id=(?<num>[0-9]+)");
            }
            return;
        }
        if (args.length != 0 && args[0].equals("literal")) {
            for (int n : new int[] {65536, 65537, 262144}) {
                for (char unit : new char[] {',', '猫'}) literal(n, unit, 32);
            }
            return;
        }
        for (int size : new int[] {0, 32, 4096, 65535, 65536, 65537}) {
            String prefix = "é".repeat(Math.max(0, size - 6));
            for (int i = 0; i < 2; i++) {
                measure("latin", size == 0 ? "" : prefix + "ÿid=42", i == 0);
                if (size > 0) {
                    measure("first", "猫" + prefix + "id=42", i == 0);
                    measure("last", prefix + "猫id=42", i == 0);
                }
            }
        }
    }
}
