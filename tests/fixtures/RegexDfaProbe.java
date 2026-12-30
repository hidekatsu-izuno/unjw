import java.util.regex.PatternSyntaxException;

public class RegexDfaProbe {
    static int effects;

    static String evaluate(String input) {
        effects++;
        return input;
    }

    static int match(String s) {
        int flags = 0;
        if (s.matches("[A-Z]+-[0-9]{2,6}")) flags |= 1;
        if (s.matches("(?:red|green|blue)/(?:ON|OFF):[0-9]+")) flags |= 2;
        if (s.matches("a|ab|abc")) flags |= 4;
        if (s.matches("[a-zA-Z0-9_]+")) flags |= 8;
        if (s.matches("(?i)ab+")) flags |= 16;
        if (s.matches("([ab]+)\\1")) flags |= 32;
        if (s.matches("(?=a)a+")) flags |= 64;
        if (s.matches("(?:x|y)*")) flags |= 128;
        return flags;
    }

    public static void main(String[] args) {
        for (String s : new String[]{"", "A-12", "ABC-1", "ABC-123456", "ABC-1234567",
                "a", "ab", "abc", "abc\n", "ABb", "aabb", "abab", "aaaa", "xyyx",
                "red/ON:2", "blue/OFF:0123456", "green/ON:2x", "🙂", "\ud800", "A-１２"}) {
            System.out.println(match(s));
        }
        StringBuilder b = new StringBuilder();
        for (int i = 1; i <= 4097; i++) {
            b.append('a');
            if (i >= 511 && i <= 513 || i == 2049 || i >= 4095) {
                String text = b.toString();
                System.out.println(text.matches("[a-zA-Z0-9_]+"));
                System.out.println((text + "\ud800").matches("[a-zA-Z0-9_]+"));
                System.out.println((text + "é").matches("[a-zA-Z0-9_]+"));
            }
        }
        if (args.length != 0) System.out.println("abc".matches("[a+"));
        try {
            System.out.println(evaluate("abc").matches("[a+"));
        } catch (PatternSyntaxException e) {
            System.out.println(e.getDescription() + "/" + e.getIndex());
        }
        try {
            System.out.println(evaluate(null).matches("a|ab"));
        } catch (NullPointerException e) {
            System.out.println("null");
        }
        System.out.println(effects);
    }
}
