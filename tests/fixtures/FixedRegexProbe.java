import java.util.regex.PatternSyntaxException;

public class FixedRegexProbe {
    static boolean ticket(String text) {
        return text.matches("[A-Z]{2}-[0-9]{4}");
    }

    public static void main(String[] args) {
        for (String input : new String[]{"AZ-0000", "aa-5678", "AB-1234", "ZZ-9999", "AB-123",
                "AA-12345", "ABC1234", "AB-１２３４", "AB-123\n", "\ud800A-1234", "", "A"}) {
            System.out.println(ticket(input));
            String local = "[A-Z]{2}-\\d{4}";
            System.out.println(input.matches(local));
            System.out.println(input.matches("(?i)[a-z]{2}-[0-9]{4}"));
        }
        try {
            ticket(null);
        } catch (NullPointerException e) {
            System.out.println(e.getClass().getName());
        }
        System.out.println("ab0deZgh".matches("ab[0-9]de[A-Z]gh"));
        System.out.println("ab0deZgH".matches("ab[0-9]de[A-Z]gh"));
        System.out.println("AA".matches("A{01}A"));
        System.out.println("".matches("a{0}"));
        System.out.println("xy".matches("x.y"));
        System.out.println("xyy".matches("x(y+)"));
        System.out.println("a.".matches("a\\."));
        String repeated = new String(new char[255]).replace('\0', '0');
        System.out.println(repeated.matches("[0-9]{255}"));
        System.out.println((repeated + "0").matches("[0-9]{256}"));
        System.out.println((repeated + "0").matches("[0-9]{255}"));
        String boundary = "INFO:" + new String(new char[4091]).replace('\0', '1');
        for (String input : new String[]{boundary, boundary + "2", boundary + "ÿ",
                boundary + "\ud800", "WARN:0", "ERROR:123456789", "INFO:12", "INFO:",
                "INFO:１", "INFO:1\n", "INFO:1:2", "error:1", "WAR:99", "INFO:" + repeated,
                "WARN:" + repeated + repeated + "x", "INFO:" + repeated + repeated + "9",
                "WARN:" + repeated.substring(5), "INFO:" + repeated.substring(6) + "x"}) {
            System.out.println(input.matches("(?:WARN|ERROR|INFO):[0-9]+"));
            System.out.println(input.matches("(?:WARN|ERROR|INFO):\\d+"));
        }
        System.out.println("aa-Ab".matches("(?:a|aa)-[A-Z]+"));
        System.out.println("aa-AB".matches("(?:a|aa)-[A-Z]+"));
        try {
            System.out.println("a".matches("[z-a]"));
        } catch (PatternSyntaxException e) {
            System.out.println(e.getClass().getName() + "/" + e.getIndex());
        }
    }
}
