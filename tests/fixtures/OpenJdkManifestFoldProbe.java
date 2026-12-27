import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.util.Arrays;
import java.util.jar.Attributes;
import java.util.jar.Manifest;

public class OpenJdkManifestFoldProbe {
    static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    static String write(String value, int width) throws Exception {
        Manifest manifest = new Manifest();
        Attributes main = manifest.getMainAttributes();
        main.put(Attributes.Name.MANIFEST_VERSION, "1.0");
        main.putValue("Test", value);
        Attributes section = new Attributes();
        section.putValue("Notes", value);
        manifest.getEntries().put("entry", section);
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        manifest.write(out);
        byte[] bytes = out.toByteArray();
        int column = 0;
        for (int i = 0; i < bytes.length; i++) {
            if (bytes[i] == '\r') {
                check(bytes[++i] == '\n', "bare CR");
                column = 0;
            } else {
                check(bytes[i] != '\n' && ++column <= width, "invalid physical line");
            }
        }
        Manifest parsed = new Manifest(new ByteArrayInputStream(bytes));
        String expected = value.replace("\r", "").replace("\n", "");
        check(expected.equals(parsed.getMainAttributes().getValue("Test")), "main value");
        check(parsed.getEntries().size() == 1 &&
              expected.equals(parsed.getAttributes("entry").getValue("Notes")), "section value");
        return out.toString("UTF-8");
    }

    public static void main(String[] args) throws Exception {
        int width = "8".equals(args[0]) ? 70 : 72;
        String text = write("Some paragraph\n\nAnother paragraph", width);
        check(text.contains("Test: Some paragraph\r\n \r\n Another paragraph\r\n"), "JDK-8222547");
        write("\r\nfirst\rsecond\n third\r\n\r\n", width);
        char[] pad = new char[width - "Test: ".length()];
        Arrays.fill(pad, 'x');
        String full = new String(pad);
        String tabs = "\t\t\t\t\t\t\t\t\t\t\t\t";
        text = write(full + "\r\n" + tabs + full + "\n" + tabs + "end", width);
        check(text.contains(full + "\r\n " + tabs), "JDK-8263924 boundary");
        write(full.substring(1) + "😀\n日本語" + full, width);
        write("line\nName: other\r\nX: value", width);
    }
}
