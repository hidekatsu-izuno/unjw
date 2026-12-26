import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.net.URLConnection;
import java.nio.charset.StandardCharsets;
import java.util.BitSet;

public class OpenJdkRangeMimeProbe {
    static boolean guess(String header, String expected) throws IOException {
        byte[] bytes = header.getBytes(StandardCharsets.US_ASCII);
        ByteArrayInputStream stream = new ByteArrayInputStream(bytes);
        String type = URLConnection.guessContentTypeFromStream(stream);
        return stream.available() == bytes.length && (expected == null ? type == null : expected.equals(type));
    }

    public static void main(String[] args) throws IOException {
        boolean wave = guess("RIFF0000WAVE", "audio/x-wav")
                && guess("RIFF0000AVI ", null) && guess("RIFF0000WEBP", null)
                && guess("RIFF", null) && guess("RIFF0000WAV", null);
        System.out.println("JDK-7069177 " + wave);

        BitSet bits = new BitSet();
        bits.set(1);
        bits.set(Integer.MAX_VALUE - 1);
        bits.set(Integer.MAX_VALUE);
        BitSet high = bits.get(Integer.MAX_VALUE - 2, Integer.MAX_VALUE);
        boolean slice = bits.get(0, 3).get(1) && high.get(1) && high.cardinality() == 1
                && bits.get(1, 1).isEmpty();
        System.out.println("JDK-8305734 " + slice);
        if (!wave || !slice) throw new AssertionError();
    }
}
