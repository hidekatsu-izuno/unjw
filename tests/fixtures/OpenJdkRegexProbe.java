import java.util.Arrays;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class OpenJdkRegexProbe {
    private static void check(int id, boolean ok) {
        if (!ok) throw new AssertionError("JDK-" + id);
        System.out.println("JDK-" + id + " PASS");
    }

    public static void main(String[] args) {
        int canon = Pattern.CANON_EQ;
        Matcher omega = Pattern.compile("(Ω)+", canon).matcher("xΩΩy");
        check(8271919, Pattern.compile("Ω", canon).matcher("Ω").matches()
                && Pattern.compile("Ω", canon).matcher("Ω").matches()
                && Pattern.compile("K", canon).matcher("K").matches()
                && Pattern.compile("K", canon).matcher("K").matches()
                && !Pattern.compile("Ω").matcher("Ω").matches()
                && !Pattern.compile("K", canon).matcher("Ｋ").matches()
                && omega.find() && omega.start() == 1 && omega.end() == 3
                && omega.group().equals("ΩΩ") && omega.group(1).equals("Ω"));

        Matcher changed = Pattern.compile("(a)").matcher("xax");
        changed.find();
        changed.usePattern(Pattern.compile("(x)"));
        check(8390449, changed.start() == 1 && changed.start(0) == 1
                && changed.end() == 2 && changed.end(0) == 2
                && changed.group() == null && changed.group(0) == null
                && changed.start(1) == -1 && changed.find() && changed.start(1) == 2);

        String high = "\ud83c";
        String galaxy = "\ud83c\udf0c";
        Matcher single = Pattern.compile("\\x{D83C}").matcher(high);
        Matcher any = Pattern.compile(".").matcher(high);
        check(8217977, single.find() && single.requireEnd()
                && !single.reset(galaxy).find() && any.find() && !any.requireEnd());

        Matcher pair = Pattern.compile("\\x{1F30C}").matcher(high);
        check(8217501, !pair.lookingAt() && pair.hitEnd()
                && !pair.reset().matches() && pair.hitEnd()
                && pair.reset(galaxy).matches() && !pair.hitEnd()
                && !pair.reset("\ud800").lookingAt() && !pair.hitEnd());

        String input = "a" + galaxy + "b";
        check(8191916, Arrays.equals(input.split(""), new String[]{"a", galaxy, "b"})
                && Arrays.equals(input.split("", 3), new String[]{"a", galaxy, "b"})
                && Arrays.equals(Pattern.compile("").split(input, -1),
                        new String[]{"a", galaxy, "b", ""})
                && Arrays.equals((high + "b").split(""), new String[]{high, "b"}));

        Matcher end = Pattern.compile("\\z").matcher("");
        check(8035042, end.find() && end.hitEnd() && end.requireEnd()
                && !end.reset("a").lookingAt() && !end.requireEnd());

        check(8033663, Pattern.matches("(?x)a#comment\u2028b", "ab")
                && Pattern.matches("(?x)a#comment\u2029b", "ab")
                && Pattern.matches("(?x)a#comment\u0085b", "ab")
                && Pattern.matches("(?dx)a#comment\u2028b", "a")
                && !Pattern.matches("(?x)a\u2028b", "ab"));
    }
}
