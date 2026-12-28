import java.awt.Font;

// JDK-8220803. U+11FF intentionally differs from the reference JDK.
public class HangulLayoutProbe {
    public static void main(String[] args) {
        char[] sample = {0x10ff, 0x1100, 0x11fe, 0x11ff, 0x1200};
        for (int i = 0; i < sample.length; i++) {
            boolean required = Font.textRequiresLayout(sample, i, i + 1);
            if (required != (i > 0 && i < 4))
                throw new AssertionError(Integer.toHexString(sample[i]));
        }
    }
}
