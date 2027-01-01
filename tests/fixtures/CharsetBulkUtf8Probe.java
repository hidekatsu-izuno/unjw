import java.nio.charset.StandardCharsets;
import java.util.Arrays;

public final class CharsetBulkUtf8Probe {
    public static void main(String[] args) {
        for (int length : new int[]{4095, 4096, 4097, 65536}) {
            char[] units = new char[length];
            Arrays.fill(units, 'a');
            for (String suffix : new String[]{"", "\u00fc", "\u6771", "\ud800\udc00",
                    "\udbff\udfff", "\ud800", "\udc00", "\ud800A", "\ud800\ud800\udc00"}) {
                String input = new String(units, 0, length - suffix.length()) + suffix;
                byte[] bytes = input.getBytes(StandardCharsets.UTF_8);
                System.out.println(bytes.length + ":" + Arrays.hashCode(bytes));
            }
            byte[] data = new byte[length];
            for (int[] suffix : new int[][]{{}, {0xc0, 0x80}, {0xc2}, {0xed, 0xa0, 0x80},
                    {0xe1, 0x80, 0x41}, {0xf0, 0x90, 0x80}, {0xf4, 0x90, 0x80, 0x80},
                    {0xf4, 0x8f, 0xbf, 0xbf}, {0xef, 0xbb, 0xbf}}) {
                Arrays.fill(data, (byte) 'a');
                data[0] = (byte) 0xef;
                data[1] = (byte) 0xbb;
                data[2] = (byte) 0xbf;
                for (int i = 0; i < suffix.length; i++) {
                    data[length - suffix.length + i] = (byte) suffix[i];
                }
                String decoded = new String(data, StandardCharsets.UTF_8);
                System.out.println(decoded.length() + ":" + decoded.hashCode());
            }
        }
    }
}
