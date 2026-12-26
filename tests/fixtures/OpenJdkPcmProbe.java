import java.io.ByteArrayInputStream;
import java.io.IOException;
import javax.sound.sampled.*;

public class OpenJdkPcmProbe {
    static void check(int bits, boolean big, int channels) throws IOException {
        int width = bits / 8;
        byte[] data = new byte[width * channels * 4];
        for (int i = 0; i < data.length; i++) data[i] = (byte) i;
        data[data.length - 1] = (byte) 0xfe;
        AudioFormat source = new AudioFormat(44100, bits, channels, true, big);
        AudioFormat target = new AudioFormat(44100, bits, channels, true, !big);
        AudioInputStream in = new AudioInputStream(new ByteArrayInputStream(data), source, 4);
        try (AudioInputStream out = AudioSystem.getAudioInputStream(target, in)) {
            byte[] converted = new byte[data.length];
            int offset = 0;
            while (offset < data.length) {
                int count = out.read(converted, offset, channels * width * 2);
                if (count <= 0) throw new AssertionError(count);
                offset += count;
            }
            for (int i = 0; i < data.length; i++) {
                int pos = i - i % width + width - 1 - i % width;
                if (converted[i] != data[pos]) throw new AssertionError(bits + " at " + i);
            }
        }
    }

    public static void main(String[] args) throws IOException {
        for (int bits : new int[]{16, 24, 32}) {
            check(bits, true, 1);
            check(bits, false, 2);
        }
        System.out.println("JDK-8073197 PASS");
    }
}
