import java.util.regex.Pattern;
import java.util.regex.PatternSyntaxException;

public final class RegexSplitUtf16Probe {
    private static void show(String[] parts) {
        StringBuilder line = new StringBuilder();
        for (String part : parts) {
            line.append('[');
            for (int i = 0; i < part.length(); i++) line.append((int) part.charAt(i)).append(',');
            line.append(']');
        }
        System.out.println(line);
    }

    public static void main(String[] args) {
        for (String text : new String[]{"\ud800bc", "\udc00bc", "\ufffdbc", "\ud800\udc00bc"}) {
            for (String expression : new String[]{"(?=b)", "\ufffd", "(", "\ud800"}) {
                try {
                    show(text.split(expression, -1));
                } catch (PatternSyntaxException e) {
                    System.out.println("String syntax " + e.getIndex());
                }
                try {
                    show(Pattern.compile(expression).split(text, -1));
                } catch (PatternSyntaxException e) {
                    System.out.println("Pattern syntax " + e.getIndex());
                }
            }
        }
    }
}
