import java.util.regex.Pattern;

public class RegexSplitWidthProbe {
    static void show(String s, String[] parts) {
        System.out.print(parts.length);
        for (String part : parts) {
            System.out.print(" " + (part == s) + "/" + part.length() + "/" + part.hashCode());
        }
        System.out.println();
    }

    public static void main(String[] args) {
        for (String expr : new String[]{",", "[,:]+", "(?=^)", "猫", "(,é)", "(ÿ)é+"}) {
            Pattern p = Pattern.compile(expr);
            for (String s : new String[]{"", "a\u0000ÿ", "猫\ud800", ",", "a,,b:", "ÿéé,é猫,é", "é\ud83d\udcbb,"}) {
                for (int limit : new int[]{-1, 0, 1, 2}) {
                    show(s, p.split(s, limit));
                    show(s, s.split(expr, limit));
                    StringBuilder b = new StringBuilder(s);
                    String[] snapshot = p.split(b, limit);
                    b.setLength(0);
                    b.append("changed");
                    show(null, snapshot);
                }
            }
        }
        if (args.length == 0) return;
        for (String expr : new String[]{",", "[,:]+", "(,é)"}) {
            Pattern p = Pattern.compile(expr);
            for (int n : new int[]{32, 65536}) {
                for (int step : new int[]{0, 1024}) {
                    char[] chars = new char[n];
                    java.util.Arrays.fill(chars, 'é');
                    if (step != 0) for (int i = step / 2; i < n; i += step) chars[i] = ',';
                    String s = new String(chars);
                    long[] times = new long[9];
                    for (int k = -3; k < times.length; k++) {
                        long start = System.nanoTime();
                        int count = 0;
                        for (int i = 0; i < 20; i++) count += p.split(s).length;
                        if (k >= 0) times[k] = (System.nanoTime() - start) / 20;
                        if (count != 20 * (1 + (step == 0 ? 0 : n / step))) throw new AssertionError();
                    }
                    java.util.Arrays.sort(times);
                    System.out.println("split " + expr + " " + n + " " + step + " " + times[4]);
                }
            }
        }
    }
}
