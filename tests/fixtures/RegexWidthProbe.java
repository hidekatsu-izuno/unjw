import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class RegexWidthProbe {
    static final Pattern SEED = Pattern.compile("id=([0-9]+)");

    // A warmed immutable String uses the compact cache. StringBuilder always
    // supplies a fresh UTF-16 slice, even when the contents fit in Latin-1.
    static Matcher seed(CharSequence input) {
        Matcher m = SEED.matcher(input);
        for (int i = 0; i < 4; i++) {
            if (!m.reset().find() || !m.hitEnd()) throw new AssertionError();
        }
        return m;
    }

    static void record(Matcher m, boolean ok) {
        System.out.print(ok + "/" + m.hitEnd() + "/" + m.requireEnd());
        if (ok) {
            for (int g = 0; g <= m.groupCount(); g++)
                System.out.print(" " + m.start(g) + "-" + m.end(g));
        }
        System.out.println();
    }

    static void exercise(CharSequence input, Pattern p) {
        Matcher m = seed(input).usePattern(p);
        record(m, m.reset().matches());
        record(m, m.reset().lookingAt());
        record(m, m.find(1));
        for (boolean transparent : new boolean[]{true, false}) {
            m.region(4, input.length() - 1).useTransparentBounds(transparent);
            while (m.find()) record(m, true);
            record(m, false);
        }
    }

    public static void main(String[] args) {
        String value = "\0\u007f\u0080ÿééÉ\r\néid=17";
        for (String expr : new String[]{"(?<=ÿ)é", "(?<!ÿ)é", "(é)\\1", "(?iu)(é)\\1",
                "é(é|É)+", "[\\x80-\\xff]+", "(?=é)", "\\R", "\\b", "(?U)\\b",
                "(é)(id)=([0-9]+)", "((é)i)d=(1|17)", "(é)()id", "(é)(?=i)d", "(ÿ)(é)é",
                "é(id|foo)=([0-9]+)", "éid=([0-9]+)$", "Āid", "^|$"}) {
            System.out.println(expr);
            Pattern p = Pattern.compile(expr);
            exercise(value, p);
            exercise(new StringBuilder(value), p);
        }
        exercise(value, Pattern.compile("é", Pattern.CANON_EQ));
        try {
            exercise(value, Pattern.compile("[é]", Pattern.CANON_EQ));
        } catch (java.util.regex.PatternSyntaxException error) {
            System.out.println(error.getDescription() + "/" + error.getIndex());
        }
        if (!"1.8".equals(System.getProperty("java.specification.version"))) {
            exercise(value, Pattern.compile("\\X"));
            exercise(value, Pattern.compile("\\b{g}"));
        }
        for (String text : new String[]{"éid=17", "💻id=17", "e\u0301id=17", "\ud800id=17"}) {
            Matcher m = seed(text);
            System.out.println(m.start(1) + "/" + m.group(1));
            m.reset("changed");
            System.out.println(m.hitEnd() + "/" + m.requireEnd());
        }
    }
}
