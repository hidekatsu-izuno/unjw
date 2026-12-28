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

    private static void splitDelimiter() {
        StringBuilder prefix = new StringBuilder();
        for (int i = 0; i < 1022; i++) prefix.append('d');
        // The first read ends with "#,". The comma alone is a later match.
        for (String pattern : new String[]{"(,)|(#,#)", "(,)|(#,(?=#)#)"}) {
            try (Scanner scanner = new Scanner(new StringReader(prefix + "#,#end"))) {
                scanner.useDelimiter(pattern);
                if (!scanner.hasNext() || !scanner.next().equals(prefix.toString()) ||
                        !scanner.next().equals("end") || scanner.hasNext()) {
                    throw new AssertionError(pattern);
                }
            }
            try (Scanner scanner = new Scanner(new StringReader(prefix + "#,"))) {
                scanner.useDelimiter(pattern);
                if (!scanner.next().equals(prefix + "#") || scanner.hasNext()) {
                    throw new AssertionError("EOF " + pattern);
                }
            }
        }
        int[] reads = {0};
        try (Scanner scanner = new Scanner(buf -> {
            if (++reads[0] > 1) throw new AssertionError("unnecessary read");
            buf.put("x ");
            return 2;
        })) {
            if (!scanner.next().equals("x")) throw new AssertionError("greedy delimiter");
        }
    }

    public static void main(String[] args) {
        splitDelimiter();
        StringBuilder input = new StringBuilder();
        for (int i = 0; i < 640; i++) input.append("1234 ");
        Pattern token = Pattern.compile("1(23)(x)?4");
        MatchResult saved = null;
        try (Scanner scanner = new Scanner(new StringReader(input.toString()))) {
            for (int i = 0; i < 640; i++) {
                int start = i * 5;
                if (!scanner.hasNext()) throw new AssertionError(i);
                if (i % 4 == 0) {
                    scanner.next();
                } else if (i % 4 == 1) {
                    scanner.nextInt();
                } else {
                    if (i % 4 == 2) scanner.next(token);
                    else scanner.findWithinHorizon(token, 0);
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
