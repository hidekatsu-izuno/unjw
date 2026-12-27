import java.io.InputStream;
import java.net.URL;

public class OpenJdkUrlReferenceProbe {
    static void resolve(int issue, String base, String spec, String expected) throws Exception {
        URL actual = new URL(new URL(base), spec);
        if (!expected.equals(actual.toExternalForm()))
            throw new AssertionError("JDK-" + issue + " expected " + expected + " got " + actual);
    }

    public static void main(String[] args) throws Exception {
        String http = "http://example.org/temp.html";
        resolve(6350928, http + "?old#frag", "?val=2", http + "?val=2");
        resolve(6350928, http, "?", http + "?");
        resolve(6350928, http, "?a?b#c", http + "?a?b#c");
        resolve(6350928, "http://example.org", "?x", "http://example.org?x");
        resolve(6350928, "file:/a/b", "?x", "file:/a/b?x");
        resolve(6350928, http, "next?x", "http://example.org/next?x");

        String jar = "jar:file:a.jar!/a/";
        for (String entry : new String[]{"..", "../", "b", "b?old"}) {
            resolve(6579275, jar + entry, "", jar + entry);
            resolve(6579275, jar + entry, "#new", jar + entry + "#new");
        }
        resolve(6350928, jar + "b?old#frag", "?x", jar + "b?x");
        resolve(6579275, jar, "../b", "jar:file:a.jar!/b");

        String name = "/\ud83d\ude00.txt";
        URL resource = OpenJdkUrlReferenceProbe.class.getResource(name);
        if (resource == null || !resource.getFile().endsWith("/%f0%9f%98%80.txt"))
            throw new AssertionError("JDK-8280911 " + resource);
        try (InputStream a = resource.openStream();
             InputStream b = OpenJdkUrlReferenceProbe.class.getResourceAsStream(name)) {
            if (a.read() != 65 || b == null || b.read() != 65)
                throw new AssertionError("JDK-8280911 content");
        }
        try {
            new URL(resource, "%ed%a0%bd%ed%b8%80.txt").openConnection();
            throw new AssertionError("invalid UTF-8 accepted");
        } catch (IllegalArgumentException expected) {}
        System.out.println("JDK-6350928 JDK-6579275 JDK-8280911 PASS");
    }
}
