import java.nio.charset.Charset;
import java.util.Arrays;

public class CoreLibraryPckProbe {
    public static void main(String[] args) {
        Charset pck = Charset.forName("x-PCK");
        byte[] aliases = {(byte) 0xee, (byte) 0xf9, (byte) 0xfa, 0x54, (byte) 0xfa, 0x5b};
        if (!"¬¬∵".equals(new String(aliases, pck))) throw new AssertionError("PCK aliases");
        byte[] canonical = {(byte) 0x81, (byte) 0xca, (byte) 0x81, (byte) 0xe6,
                            (byte) 0x82, (byte) 0xb0, (byte) 0x82, (byte) 0xcc};
        if (!Arrays.equals(canonical, "¬∵げの".getBytes(pck))) throw new AssertionError("PCK encoder");
        if (!"￢￢∵".equals(new String(aliases, Charset.forName("windows-31j")))) {
            throw new AssertionError("windows-31j");
        }
    }
}
