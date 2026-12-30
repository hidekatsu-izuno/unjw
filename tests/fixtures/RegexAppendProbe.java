import java.util.regex.*;

public class RegexAppendProbe {
    static String sample(int n) {
        StringBuilder s = new StringBuilder();
        while (s.length() < n) s.append("éid=43\u0000\ud83d\udcbb");
        return s.append("尾\ud800").toString();
    }

    static String rewrite(Pattern p, String text) {
        Matcher m = p.matcher(text);
        StringBuffer out = new StringBuffer();
        while (m.find()) m.appendReplacement(out, "[$1:${num}:$0]");
        return m.appendTail(out).toString();
    }

    public static void main(String[] args) {
        Pattern p = Pattern.compile("id=(?<num>[0-9]+)");
        for (int size : new int[]{65536, 65537, 262144}) {
            char[] pad = new char[size - 12];
            java.util.Arrays.fill(pad, '猫');
            String input = "id=12;id=34;" + new String(pad);
            for (Pattern pattern : new Pattern[]{p, Pattern.compile("id=12"), Pattern.compile("[0-9]+")}) {
                Matcher repeated = pattern.matcher(input);
                StringBuffer output = new StringBuffer(size);
                while (repeated.find()) repeated.appendReplacement(output, "<$0>");
                if (repeated.appendTail(output) != output) throw new AssertionError();
                System.out.println(output.length() + "/" + output.toString().hashCode() + "/" + repeated.hitEnd());
                output.setLength(0);
                System.out.println(repeated.appendTail(output).length());
            }
        }
        StringBuilder mutable = new StringBuilder("id=35left");
        Matcher changed = p.matcher(mutable);
        if (!changed.find()) throw new AssertionError();
        StringBuffer sink = new StringBuffer();
        changed.appendReplacement(sink, "$1");
        mutable.setCharAt(5, 'L');
        System.out.println(changed.appendTail(sink));
        mutable.setLength(1);
        try {
            changed.appendTail(sink);
            throw new AssertionError();
        } catch (IndexOutOfBoundsException expected) {
            System.out.println("short/" + sink);
        }
        for (int size : new int[]{0, 128, 1024, 4096}) {
            String in = sample(size);
            String result = rewrite(p, in);
            System.out.println(result.length() + " " + result.hashCode());
            if (args.length > 0) {
                long[] times = new long[7];
                for (int i = -2; i < times.length; i++) {
                    long start = System.nanoTime();
                    String again = rewrite(p, in);
                    if (i >= 0) times[i] = System.nanoTime() - start;
                    if (!again.equals(result)) throw new AssertionError();
                }
                java.util.Arrays.sort(times);
                System.out.println("append " + in.length() + " " + times[3]);
            }
        }
        for (String s : new String[]{"", "abc", "\\", "$", "\\E", "\\E\\E", "x\\\\E$猫", "\ud800\u0000ÿ"}) {
            String quoted = Matcher.quoteReplacement(s);
            System.out.println((quoted == s) + "/" + quoted.hashCode() + "/" + Pattern.quote(s).hashCode());
        }
        Matcher m = p.matcher("a id=12 b");
        StringBuffer out = new StringBuffer();
        while (m.find()) {
            try {
                m.appendReplacement(out, "$");
                throw new AssertionError();
            } catch (IllegalArgumentException expected) {
                System.out.println(m.group(1));
            }
            m.appendReplacement(out, "$1");
        }
        System.out.println(m.appendTail(out));
        m.reset("id=7");
        System.out.println(m.appendTail(new StringBuffer()));
    }
}
