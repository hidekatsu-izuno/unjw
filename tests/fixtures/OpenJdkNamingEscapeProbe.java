import javax.naming.CompositeName;
import javax.naming.Name;

public class OpenJdkNamingEscapeProbe {
    public static void main(String[] args) throws Exception {
        String slashes = "";
        for (int n = 1; n <= 5; n++) {
            slashes += "\\";
            for (String prefix : new String[]{"", "part/", "\"part/", "a/b/c"}) {
                for (String suffix : new String[]{"", "#", " TEST", "/a", "\"", "'"}) {
                    String component = prefix + slashes + suffix;
                    Name name = new CompositeName().add(component);
                    check(name);
                    check(name.add("tail"));
                }
            }
        }
    }

    private static void check(Name name) throws Exception {
        String text = name.toString();
        if (!name.equals(new CompositeName(text))) throw new AssertionError(text);
    }
}
