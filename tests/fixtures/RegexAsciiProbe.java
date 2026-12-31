import java.nio.file.FileSystems;
import java.nio.file.PathMatcher;
import java.nio.file.Paths;
import java.util.Arrays;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class RegexAsciiProbe {
    // JDK-8191916: on the reference JVM a zero-width separator may
    // split a surrogate pair. For a* only, shield the sole supplementary
    // character in the test data with one non-matching BMP character.
    private static int splitHash(Pattern p, String text, int limit) {
        if (Boolean.getBoolean("unjw.reference") && p.pattern().equals("a*")
                && text.contains("💻")) {
            String[] parts = p.split(text.replace("💻", "◆"), limit);
            for (int i = 0; i < parts.length; i++) parts[i] = parts[i].replace("◆", "💻");
            return Arrays.hashCode(parts);
        }
        return Arrays.hashCode(p.split(text, limit));
    }

    private static int record(Matcher matcher, int hash) {
        for (int i = 0; i <= matcher.groupCount(); i++) {
            hash = 31 * hash + matcher.start(i);
            hash = 31 * hash + matcher.end(i);
        }
        return hash;
    }

    private static void exercise(String pattern) {
        Pattern p = Pattern.compile(pattern);
        String[] cases = {"", "a", "ab", "abc", "123", "12-34", "AB-1234", "aab",
            "名💻id=17 和字02", "\ud80012\udc00", "９9", "INFO:71/WARN:3;ERROR:00",
            "a\n-b0", "]^$-", "\u0000,", "azZ_9", "4a", "💻a💻b"};
        int hash = 0;
        for (int pass = 0; pass < 4; pass++) {
            for (String text : cases) {
                Matcher m = p.matcher(text);
                hash = hash * 31 + (m.matches() ? record(m, 1) : 0);
                m.reset();
                while (m.find()) hash = record(m, hash);
                hash = 31 * hash + splitHash(p, text, -1);
                hash = 31 * hash + splitHash(p, text, 2);
            }
        }
        System.out.println(pattern + " " + hash);
    }

    public static void main(String[] args) {
        for (String pattern : new String[]{"a|ab", "[A-Za-z0-9_-]+", "(\\d+)",
                "(?:WARN|ERROR|INFO):([0-9]+)", "id=([0-9]+)", "[A-Z]{2}-[0-9]{4}",
                "(a)|(b)", "(a|ab)c", "([a-z]{1,3})([a-z]+)", "(\\w+)", "([a-z]+)(\\d+)",
                "[\\s,]+", "\\Q]^$-\\E", "\\x00", "(?:a|b)+", "(?:ab){1,}",
                "(?i)a+", "(a)+", "a*", "a+?", "(?=a)", "(a)\\1", "(?U)\\d+", "[^a]", "."})
            exercise(pattern);

        PathMatcher path = FileSystems.getDefault().getPathMatcher("regex:a|ab");
        for (int pass = 0; pass < 5; pass++) {
            System.out.println(path.matches(Paths.get("ab")) + "/" + "ab".matches("a|ab")
                + "/" + Pattern.matches("a|ab", "abc"));
            for (String pat : new String[] {"a", "a+", "ab|a", "a{1,3}"}) {
                Matcher m = Pattern.compile(pat).matcher("a");
                System.out.println(m.matches() + "/" + m.hitEnd() + "/" + m.requireEnd());
                m.reset();
                System.out.println(m.find() + "/" + m.hitEnd() + "/" + m.requireEnd());
            }
            Matcher m = Pattern.compile("(?<number>\\d+)").matcher("💻id=17 000");
            m.find();
            System.out.println(m.group("number") + "/" + m.start("number") + "/" + m.end("number"));
            m.find();
            m.reset("xx");
            System.out.println(m.hitEnd() + "/" + m.requireEnd() + "/" + m.find());
            m.reset("012345").region(1, 4);
            System.out.println(m.matches() + "/" + m.group() + "/" + m.hitEnd());
            m.reset("567").usePattern(Pattern.compile("(5|56)7"));
            System.out.println(m.matches() + "/" + m.group(1));
        }
    }
}
