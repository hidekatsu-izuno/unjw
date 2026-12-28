import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.util.Arrays;
import javax.sound.sampled.*;

public class AiffChunkProbe {
    static byte[] write(byte... data) throws Exception {
        AudioFormat format = new AudioFormat(44100, 8, 1, true, true);
        AudioInputStream in = new AudioInputStream(new ByteArrayInputStream(data), format, data.length);
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        int count = AudioSystem.write(in, AudioFileFormat.Type.AIFF, out);
        if (count != out.size()) throw new AssertionError("write count");
        return out.toByteArray();
    }

    static void read(byte[] file, int... expected) throws Exception {
        try (AudioInputStream in = AudioSystem.getAudioInputStream(new ByteArrayInputStream(file))) {
            if (in.getFrameLength() != expected.length) throw new AssertionError("frame count");
            for (int value : expected) {
                if (in.read() != value) throw new AssertionError("sample");
            }
            if (in.read() != -1) throw new AssertionError("trailing sample");
        }
    }

    static void reject(byte[] file) throws Exception {
        try {
            AudioSystem.getAudioInputStream(new ByteArrayInputStream(file));
            throw new AssertionError("invalid size accepted");
        } catch (UnsupportedAudioFileException expected) {
        }
    }

    public static void main(String[] args) throws Exception {
        byte[] odd = write((byte) 7);
        if (odd.length != 56 || odd[7] != 48 || odd[45] != 9 || odd[55] != 0)
            throw new AssertionError("SSND padding");
        read(odd, 7);
        byte[] even = write((byte) 3, (byte) 5);
        if (even.length != 56 || even[7] != 48 || even[45] != 10)
            throw new AssertionError("even size");
        read(even, 3, 5);
        byte[] offset = even.clone();
        offset[25] = 1;
        offset[49] = 1;
        read(offset, 5);
        byte[] empty = Arrays.copyOf(odd, 38);
        empty[7] = 30;
        empty[25] = 0;
        read(empty);
        empty[25] = 1;
        reject(empty);
        reject(Arrays.copyOf(even, 55));
        odd[25] = 2;
        reject(odd);
    }
}
