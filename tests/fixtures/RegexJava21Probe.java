import java.util.regex.MatchResult;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public final class RegexJava21Probe {
    private static String join(String[] pieces) {
        StringBuilder result = new StringBuilder();
        for (String piece : pieces) result.append('[').append(piece).append(']');
        return result.toString();
    }

    public static void main(String[] args) {
        System.out.println(join(Pattern.compile("[0-9]+").splitWithDelimiters("a12b34", 0)));
        System.out.println(join("a12b34".splitWithDelimiters("[0-9]+", -1)));
        System.out.println(join("a12b34".splitWithDelimiters("[0-9]+", 2)));
        for (int limit : new int[]{-1, 0, 1, 2, 3}) {
            for (String s : new String[]{"", ",", ",,é,猫,", "💻,x", "abc"}) {
                Pattern separator = Pattern.compile(",+");
                StringBuilder b = new StringBuilder(s);
                String[] split = separator.splitWithDelimiters(b, limit);
                b.setLength(0);
                System.out.println(join(split));
                System.out.println(join(s.splitWithDelimiters("(?=x)", limit)));
            }
        }
        Matcher matcher = Pattern.compile("(?<n>[0-9]+)").matcher("a12b34");
        System.out.println("initial " + matcher.hasMatch());
        StringBuilder result = new StringBuilder();
        matcher.find();
        MatchResult snapshot = matcher.toMatchResult();
        matcher.appendReplacement(result, "${n}!");
        matcher.find();
        matcher.appendReplacement(result, "${n}?");
        matcher.appendTail(result);
        System.out.println(snapshot.hasMatch() + " " + snapshot.start("n") + " " + snapshot.end("n")
            + " " + snapshot.group("n") + " " + result);
    }
}
