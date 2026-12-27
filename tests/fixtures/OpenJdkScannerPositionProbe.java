import java.io.StringReader;
import java.util.Scanner;
import java.util.regex.MatchResult;
import java.util.regex.Pattern;

public class OpenJdkScannerPositionProbe {
    private static void check(MatchResult m, int start) {
        if (m.start() != start || m.end() != start + 4 || !"1234".equals(m.group())) {
            throw new AssertionError(start + " vs " + m.start() + ".." + m.end());
        }
    }

    public static void main(String[] args) {
        StringBuilder input = new StringBuilder();
        for (int i = 0; i < 640; i++) input.append("1234 ");
        Pattern token = Pattern.compile("1(23)(x)?4");
        MatchResult saved = null;
        try (Scanner scanner = new Scanner(new StringReader(input.toString()))) {
            for (int i = 0; i < 640; i++) {
                int start = i * 5;
                if (!scanner.hasNext()) throw new AssertionError(i);
                if (i % 3 == 0) {
                    scanner.next();
                } else if (i % 3 == 1) {
                    scanner.nextInt();
                } else {
                    scanner.next(token);
                    MatchResult m = scanner.match();
                    if (m.start(1) != start + 1 || m.end(1) != start + 3 ||
                            !"23".equals(m.group(1)) || m.start(2) != -1 || m.end(2) != -1) {
                        throw new AssertionError(start);
                    }
                    if (i == 302) saved = m;
                }
                check(scanner.match(), start);
            }
        }
        check(saved, 302 * 5);
        java.util.regex.Matcher matcher = token.matcher("1234");
        if (!matcher.matches()) throw new AssertionError();
        check(matcher.toMatchResult(), 0);
    }
}
