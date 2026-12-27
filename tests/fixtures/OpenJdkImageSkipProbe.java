import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import javax.imageio.stream.ImageInputStream;
import javax.imageio.stream.MemoryCacheImageInputStream;
import javax.imageio.stream.MemoryCacheImageOutputStream;

public class OpenJdkImageSkipProbe {
    private static void check(long expected, long actual) {
        if (expected != actual) {
            throw new AssertionError("expected " + expected + ", got " + actual);
        }
    }

    private static void exercise(ImageInputStream in) throws Exception {
        in.seek(0);
        in.setBitOffset(4);
        check(1, in.skipBytes(1));
        check(0, in.getBitOffset());
        check(2, in.skipBytes(Long.MAX_VALUE));
        check(3, in.getStreamPosition());
        check(-1, in.read());
        in.seek(1);
        check(22, in.read());
        check(1, in.skipBytes(Integer.MAX_VALUE));
        check(3, in.getStreamPosition());
        in.seek(8);
        check(0, in.skipBytes(5L));
        check(8, in.getStreamPosition());
        in.seek(0);
    }

    public static void main(String[] args) throws Exception {
        try (ImageInputStream empty = new MemoryCacheImageInputStream(
                new ByteArrayInputStream(new byte[0]))) {
            check(0, empty.skipBytes(5000));
            check(0, empty.skipBytes(5000L));
            check(0, empty.getStreamPosition());
        }
        byte[] data = {11, 22, 33};
        try (ImageInputStream in = new MemoryCacheImageInputStream(new ByteArrayInputStream(data))) {
            check(-1, in.length());
            exercise(in);
        }
        try (MemoryCacheImageOutputStream out = new MemoryCacheImageOutputStream(new ByteArrayOutputStream())) {
            out.write(data);
            check(3, out.length());
            exercise(out);
        }
    }
}
