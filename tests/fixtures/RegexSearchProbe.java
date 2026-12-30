import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class RegexSearchProbe {
    private static void scan(Matcher matcher) {
        int count = 0, hash = 0;
        while (matcher.find()) {
            count++;
            hash = 31 * hash + matcher.start() * 17 + matcher.end();
            if (matcher.groupCount() > 0) hash += matcher.start(1);
        }
        System.out.println(count + "/" + hash + "/" + matcher.hitEnd() + "/" + matcher.requireEnd());
    }

    private static void largeLiteral() {
        for (int n : new int[] {65536, 65537, 262144}) {
            char[] units = new char[n];
            java.util.Arrays.fill(units, 'x');
            units[0] = units[3] = units[n - 1] = '猫';
            units[1] = '\ud800';
            units[2] = '\udc00';
            units[n - 3] = '\ud800';
            units[n - 2] = ',';
            Matcher m = Pattern.compile("猫").matcher(new String(units));
            scan(m);
            scan(m.reset().region(2, n - 1).useTransparentBounds(true));
            System.out.println(m.find(3) + "/" + m.start() + "/" + m.hitEnd());
            System.out.println(m.reset().region(n - 1, n).matches() + "/" + m.requireEnd());
            System.out.println(m.reset().lookingAt() + "/" + m.end());
            scan(m.reset().usePattern(Pattern.compile(",")));
            scan(m.reset().usePattern(Pattern.compile("(?<=,)猫")));
        }
    }

    private static void terminalRanges() {
        char[] units = new char[65537];
        java.util.Arrays.fill(units, '3');
        String digits = new String(units);
        for (String expression : new String[]{"id=(([0-9]+))", "id=(([0-9]{2,}))",
                "id=(([0-9]{1,65536}))"}) {
            Pattern pattern = Pattern.compile(expression);
            for (String suffix : new String[]{"", "x", "\ud800"}) {
                Matcher m = pattern.matcher("id=" + digits + suffix);
                for (int end : new int[]{3 + digits.length() + suffix.length(), 3 + 65536, 4, 3}) {
                    m.region(0, end);
                    boolean ok = m.matches();
                    System.out.println(ok + "/" + (ok ? m.start(1) + ":" + m.end(2) : "-")
                            + "/" + m.hitEnd() + "/" + m.requireEnd());
                }
            }
        }
        // A lookbehind can consume past its required end before backtracking.
        Matcher behind = Pattern.compile("(?<=([0-9]{1,4}))3").matcher("1234");
        if (!behind.find()) throw new AssertionError();
        System.out.println(behind.start() + "/" + behind.group(1));
    }

    private static void largeCaptures() {
        char[] body = new char[65537];
        java.util.Arrays.fill(body, 'x');
        String text = "id=;id=4;" + new String(body) + "\ud800id=579";
        for (String expression : new String[]{"id=(?<num>[0-9]+)", "id=(?<num>[0-9]*)",
                "id=(?<num>[0-9])", "id=(?<num>[0-9]{2,})", "id=(?<num>[0-9]+)9"}) {
            Matcher matcher = Pattern.compile(expression).matcher(text);
            int start = text.length() - 6;
            if (!matcher.find(start)) throw new AssertionError();
            java.util.regex.MatchResult snapshot = matcher.toMatchResult();
            System.out.println(matcher.group("num") + "/" + matcher.start("num")
                    + "/" + matcher.hitEnd() + "/" + matcher.requireEnd());
            matcher.region(start, text.length() - 1);
            boolean prefix = matcher.lookingAt();
            System.out.println(prefix + "/" + (prefix ? matcher.group("num") : "-")
                    + "/" + matcher.hitEnd() + "/" + matcher.requireEnd());
            System.out.println(matcher.matches() + "/" + matcher.hitEnd());
            scan(matcher.reset());
            System.out.println(snapshot.group(1) + "/" + snapshot.end(1));
        }
    }

    private static void cachedWidths() {
        Pattern ascii = Pattern.compile("id=([0-9]+)");
        Pattern general = Pattern.compile("(.)(?=id=)");
        for (char marker : new char[]{0, 0x7f, 0x80, 0xff, 0x100, 0x301, '猫', 0xd800, 0xdfff}) {
            char[] chars = new char[4096];
            java.util.Arrays.fill(chars, 'a');
            chars[4095] = marker;
            String input = new String(chars) + "id=42";
            for (boolean asciiFirst : new boolean[]{true, false}) {
                Matcher m = (asciiFirst ? ascii : general).matcher(input);
                if (!asciiFirst) {
                    if (!m.find()) throw new AssertionError();
                    m.reset().usePattern(ascii);
                }
                if (!m.find()) throw new AssertionError();
                java.util.regex.MatchResult result = m.toMatchResult();
                m.reset().usePattern(general).region(4095, input.length());
                if (!m.lookingAt()) throw new AssertionError();
                int value = m.group(1).charAt(0);
                m.reset("other");
                System.out.println((int) marker + "/" + value + "/" + result.start(1)
                        + "/" + result.end() + "/" + result.group(1));
            }
        }
    }

    private static void compactInput() {
        Pattern pattern = Pattern.compile("id=([0-9]+)");
        Pattern unicode = Pattern.compile("(é|ÿ|Ā|💻)");
        for (int n : new int[]{32, 4096, 65535, 65536, 65537}) {
            char[] chars = new char[n];
            java.util.Arrays.fill(chars, 'é');
            String text = new String(chars) + "ÿid=17";
            for (String suffix : new String[]{"", "Ā", "💻", "\ud800"}) {
                String value = text.substring(6) + suffix;
                Matcher m = pattern.matcher(value);
                if (!m.find()) throw new AssertionError();
                System.out.println(m.start(1) + "/" + m.group(1) + "/" + m.hitEnd());
                m.reset().usePattern(unicode).region(n - 7, value.length());
                while (m.find()) System.out.println(m.start() + "/" + m.group(1));
                m.reset().usePattern(pattern);
                m.find();
                m.reset("new input");
                System.out.println(m.hitEnd() + "/" + m.requireEnd());
            }
        }
    }

    public static void main(String[] args) {
        Pattern ids = Pattern.compile("id=([0-9]+)");
        StringBuilder text = new StringBuilder();
        for (int i = 0; i < 128; i++) text.append("id=17 iiiiiiiiiiiiiiiiiiiiiiiiii");
        Matcher m = ids.matcher(text.toString());
        scan(m);
        scan(m.reset().region(4, 2030));
        scan(m.reset("id=1 ...."));
        scan(m.reset(".... id=2"));
        System.out.println(m.find(0) + "/" + m.group(1));
        StringBuilder live = new StringBuilder("id=3 xd=4");
        m.reset(live);
        System.out.println(m.find());
        live.setCharAt(5, 'i');
        scan(m);
        scan(Pattern.compile("aa(?=b)").matcher("aaab"));
        scan(Pattern.compile("abc$").matcher("😀abc"));
        scan(Pattern.compile("abc").matcher("\u6100\u0000abcab"));
        scan(Pattern.compile("(?i)abc").matcher("ABC"));
        scan(Pattern.compile("abc|def").matcher("defabc"));
        scan(Pattern.compile("(?=a)").matcher("aaa"));
        compactInput();
        largeLiteral();
        largeCaptures();
        terminalRanges();
        cachedWidths();
        for (String regex : new String[]{"(?<=ABC)X", "(?<!ABC)X", "(?<=東京)X",
                "日本語[0-9]+", "([a-z]+)ab", "([a-z]{1,5})(a+)b",
                "(a*)a\\1", "([a-z]+)(?:ab|bc)", "([a-z]+?)([a-z]*)ab",
                "([a-z]+)++b", "([a-z]*)([a-z]+)b", "(?:a+|b+)c"}) {
            Pattern p = Pattern.compile(regex);
            for (String sample : new String[]{"", "ABCX東京XX", "日本語12💻日本語3",
                    "aaaaab", "aaa", "abc", "baaabc", "aa💻ab", "a\ud800ab"}) {
                scan(p.matcher(sample));
            }
        }
        for (boolean transparent : new boolean[]{true, false}) {
            scan(Pattern.compile("(?<=ABC)X").matcher("ABCX").region(3, 4)
                    .useTransparentBounds(transparent));
        }
    }
}
