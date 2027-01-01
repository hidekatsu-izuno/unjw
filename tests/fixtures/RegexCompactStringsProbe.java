import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class RegexCompactStringsProbe {
    public static void main(String[] args) {
        byte[] bytes = new byte[256];
        char[] chars = new char[256];
        for (int i = 0; i < 256; i++) {
            bytes[i] = (byte) i;
            chars[i] = (char) i;
        }
        String latin = new String(bytes, StandardCharsets.ISO_8859_1);
        String copy = new String(chars);
        String wide = "\u0100" + latin + "\ud800\ud83d\ude00";
        Pattern high = Pattern.compile("([\\x80-\\xff]+)\\1");
        for (String s : new String[]{latin, copy, wide.substring(1, 257),
                new StringBuilder(wide).substring(1, 257)}) {
            System.out.println(s.equals(latin) + "/" + (s.intern() == latin.intern()));
            System.out.println(s.compareTo(wide) + "/" + s.hashCode());
            Matcher m = high.matcher(wide + s.substring(128)).region(1, 257);
            System.out.println(m.find());
            m.reset(s + s.substring(128));
            if (!m.find()) throw new AssertionError();
            System.out.println(m.start() + "/" + m.end() + "/" + m.group(1).hashCode());
            System.out.println(m.replaceAll("\u0100$1").hashCode());
        }
        char[] longChars = new char[8192];
        Arrays.fill(longChars, '\u00ff');
        String a = new String(longChars);
        longChars[8191] = '\u0100';
        String b = new String(longChars);
        longChars[8191] = '\u0101';
        String c = new String(longChars);
        for (String x : new String[]{a, b, c}) {
            String y = new String(x.toCharArray());
            System.out.println(x.equals(y) + "/" + x.compareTo(y) + "/" + x.compareTo(a)
                    + "/" + x.compareTo(b) + "/" + x.compareTo(c));
        }
    }
}
