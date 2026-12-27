import java.io.*;
import java.util.Arrays;
import java.util.zip.*;

public class OpenJdkInflaterFinishProbe {
    static class Target extends ByteArrayOutputStream {
        int closes;
        public void close() { closes++; }
    }

    static void truncated(byte[] data, int length, boolean supplied, boolean close) throws Exception {
        Target target = new Target();
        Inflater inf = supplied ? new Inflater() : null;
        InflaterOutputStream out = supplied ? new InflaterOutputStream(target, inf, 2)
                : new InflaterOutputStream(target);
        try {
            out.write(data, 0, length);
            out.flush();
            try {
                if (close) out.close();
                else out.finish();
                throw new AssertionError("accepted " + length);
            } catch (EOFException expected) {}
            out.close();
            if (target.closes != 1) throw new AssertionError("close count");
            if (supplied) inf.reset();
        } finally {
            if (supplied) inf.end();
        }
    }

    public static void main(String[] args) throws Exception {
        byte[] plain = {1, 2, 3};
        ByteArrayOutputStream compressed = new ByteArrayOutputStream();
        int split;
        try (DeflaterOutputStream z = new DeflaterOutputStream(compressed, true)) {
            z.write(plain);
            z.flush();
            split = compressed.size();
        }
        byte[] data = compressed.toByteArray();
        for (boolean supplied : new boolean[]{false, true}) {
            truncated(data, 1, supplied, false);
            truncated(data, split, supplied, true);
            truncated(data, data.length - 1, supplied, false);
        }
        Target target = new Target();
        try (InflaterOutputStream out = new InflaterOutputStream(target)) {
            out.write(data, 0, split);
            out.flush();
            out.write(data, split, data.length - split);
            out.finish();
        }
        if (!Arrays.equals(plain, target.toByteArray())) throw new AssertionError("data");
        try (InflaterOutputStream empty = new InflaterOutputStream(new Target())) {
            empty.write(data, 0, 0);
            empty.finish();
        }
        System.out.println("JDK-8369807 PASS");
    }
}
