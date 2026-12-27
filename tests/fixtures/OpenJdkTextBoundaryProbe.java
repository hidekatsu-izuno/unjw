import java.text.BreakIterator;
import java.text.StringCharacterIterator;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class OpenJdkTextBoundaryProbe {
    static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    static void endpoints(BreakIterator it) {
        it.setText("a. B.");
        it.first();
        check(it.following(5) == BreakIterator.DONE && it.current() == 0, "JDK-8015110 following");
        it.last();
        check(it.preceding(0) == BreakIterator.DONE && it.current() == 5, "JDK-8015110 preceding");
        int prior = it.preceding(5);
        check(prior >= 0 && prior < 5 && it.current() == prior, "preceding(end)");
        check(it.following(5) == BreakIterator.DONE && it.current() == prior, "position");
        it.setText(new StringCharacterIterator("xxa. B.yy", 2, 7, 2));
        check(it.first() == 2 && it.following(7) == BreakIterator.DONE && it.current() == 2,
              "JDK-8015110 subrange end");
        check(it.last() == 7 && it.preceding(2) == BreakIterator.DONE && it.current() == 7,
              "JDK-8015110 subrange start");
        it.setText("");
        check(it.following(0) == BreakIterator.DONE && it.preceding(0) == BreakIterator.DONE,
              "empty");
    }

    static void lines() {
        BreakIterator it = BreakIterator.getLineInstance(Locale.US);
        it.setText("The 1940’s and 1960’s. ");
        check(it.following(4) == 11 && it.preceding(11) == 4, "JDK-6609664 decade");
        check(!it.isBoundary(9) && !it.isBoundary(20), "JDK-6609664 internal break");
        it.setText("don’t stop");
        check(it.following(0) == 6, "JDK-6609664 contraction");
        it.setText("‘word’ next");
        check(it.isBoundary(7), "closing quotation mark");
    }

    static void quoted() {
        int flags = Pattern.CANON_EQ;
        Pattern p = Pattern.compile("\\Qé\\E", flags);
        check(p.matcher("é").matches() && p.matcher("e\u0301").matches(), "JDK-8032926 NFC");
        check(Pattern.compile(Pattern.quote("e\u0301.*"), flags).matcher("é.*").matches(),
              "JDK-8032926 NFD");
        check(!Pattern.compile(Pattern.quote("é.*"), flags).matcher("éxyz").matches(),
              "metacharacters remain quoted");
        Matcher m = Pattern.compile("(\\Qé\\E)+!", flags).matcher("xée\u0301!");
        check(m.find() && m.start() == 1 && m.end() == 5 && "e\u0301".equals(m.group(1)),
              "JDK-8032926 original offsets");
        check(Pattern.compile("\\Qé", flags).matcher("e\u0301").matches(), "quote to end");
        check(!Pattern.compile("\\Qé\\E").matcher("e\u0301").matches(), "no CANON_EQ");
    }

    public static void main(String[] args) {
        endpoints(BreakIterator.getCharacterInstance(Locale.US));
        endpoints(BreakIterator.getWordInstance(Locale.US));
        endpoints(BreakIterator.getLineInstance(Locale.US));
        endpoints(BreakIterator.getSentenceInstance(Locale.US));
        lines();
        quoted();
    }
}
