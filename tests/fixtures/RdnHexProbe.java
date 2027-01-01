import javax.naming.ldap.Rdn;
import java.util.Arrays;

public class RdnHexProbe {
    public static void main(String[] args) {
        for (String raw : new String[]{"#", "#00Ff", "#+1", "#00+1", "#-1", "#G0", "#a",
                "#１２ａＦ", "#١B", "#あ", "#😀", "\\１２", "\\１F", "\\é", "\\あ",
                "\\C3\\A9", "\\C3\\Ａ９", "\\f", "\\+1", "\\0g", "\\", "a\\ "}) {
            try {
                Object value = Rdn.unescapeValue(raw);
                if (value instanceof byte[]) {
                    System.out.println(Arrays.toString((byte[]) value));
                } else {
                    String text = (String) value;
                    for (int i = 0; i < text.length(); ++i) {
                        System.out.print((int) text.charAt(i));
                        System.out.print(' ');
                    }
                    System.out.println();
                }
            } catch (IllegalArgumentException ex) {
                System.out.println("IllegalArgumentException");
            }
        }
    }
}
