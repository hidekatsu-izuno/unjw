import java.io.*;
import java.nio.*;
import java.nio.charset.*;
import java.util.Arrays;

public class OpenJdkCodecProbe {
    static int failures;

    static class Tail extends CharsetDecoder {
        int pending = 3;
        Tail() { super(StandardCharsets.US_ASCII, 1, 1); }

        protected CoderResult decodeLoop(ByteBuffer in, CharBuffer out) {
            while (in.hasRemaining()) {
                if (!out.hasRemaining()) return CoderResult.OVERFLOW;
                out.put((char) in.get());
            }
            return CoderResult.UNDERFLOW;
        }

        protected CoderResult implFlush(CharBuffer out) {
            while (pending > 0) {
                if (!out.hasRemaining()) return CoderResult.OVERFLOW;
                out.put('!');
                pending--;
            }
            return CoderResult.UNDERFLOW;
        }
    }

    static class Growing extends InputStream {
        byte[] bytes = {-1, -2, 65, 0, 66, 0};
        int limit = 4, index;
        public int read() { return index < limit ? bytes[index++] & 255 : -1; }
    }

    static void check(int id, boolean ok) {
        System.out.println("JDK-" + id + (ok ? " PASS" : " FAIL"));
        if (!ok) failures++;
    }

    static boolean tail() throws IOException {
        try (Reader r = new InputStreamReader(new ByteArrayInputStream(new byte[]{65}), new Tail())) {
            return r.read() == 'A' && r.read() == '!' && r.read() == '!' && r.read() == '!'
                    && r.read() == -1 && r.read() == -1;
        }
    }

    static boolean legal(String name) {
        CharsetEncoder e = Charset.forName(name).newEncoder();
        return e.isLegalReplacement(new byte[]{65}) && !e.isLegalReplacement(new byte[]{27})
                && e.replaceWith(new byte[]{65}).replacement()[0] == 65;
    }

    static boolean replace(String name) throws Exception {
        Charset cs = Charset.forName(name);
        String text = "　😀A";
        CharsetEncoder e = cs.newEncoder().onUnmappableCharacter(CodingErrorAction.REPLACE);
        return "　?A".equals(new String(text.getBytes(cs), cs))
                && "　?A".equals(cs.decode(e.encode(CharBuffer.wrap(text))).toString());
    }

    public static void main(String[] args) throws Exception {
        Charset windows = Charset.forName("x-windows-iso2022jp");
        String symbols = "√∫⊥￢";
        byte[] standard = {27,36,66, 0x22,0x65, 0x22,0x69, 0x22,0x5d, 0x22,0x4c, 27,40,66};
        byte[] extended = {27,36,66, 0x2d,0x75, 0x2d,0x72, 0x2d,0x76, 0x7c,0x7b, 27,40,66};
        check(6824780, Arrays.equals(symbols.getBytes(windows), standard)
                && windows.newEncoder().encode(CharBuffer.wrap(symbols)).equals(ByteBuffer.wrap(standard))
                && new String(standard, windows).equals(symbols)
                && new String(extended, windows).equals(symbols));
        check(4744247, tail());
        Growing g = new Growing();
        try (Reader r = new InputStreamReader(g, "UTF-16")) {
            int a = r.read(), end = r.read();
            g.limit = 6;
            check(6969285, a == 'A' && end == -1 && r.read() == 'B' && r.read() == -1);
        }
        check(6636793, legal("x-ISO-2022-CN-CNS") && legal("x-ISO-2022-CN-GB"));
        check(8266013, replace("ISO-2022-KR") && replace("x-IBM930")
                && replace("x-ISO-2022-CN-GB") && replace("x-ISO-2022-CN-CNS"));
        byte[] sign = {(byte)0xfc, (byte)0xfb};
        check(6824785, new String(sign, "eucJP-Open").equals("￢")
                && Arrays.equals("￢".getBytes("eucJP-Open"), sign)
                && new String(new byte[]{(byte)0xa4, (byte)0xb2}, "eucJP-Open").equals("げ"));
        if (failures != 0) throw new AssertionError(failures);
    }
}
