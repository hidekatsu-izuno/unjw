import java.nio.ByteBuffer;
import java.nio.LongBuffer;
import java.util.BitSet;

// Run separately from the small probes. Each input needs just over 256 MiB.
public class BitSetCapacityProbe {
    static void words() {
        int limit = Integer.MAX_VALUE / Long.SIZE + 1;
        long[] data = new long[limit + 1];
        data[limit] = 1;
        try {
            BitSet.valueOf(data);
            throw new AssertionError("long[]");
        } catch (IllegalArgumentException expected) {}
        LongBuffer buffer = LongBuffer.wrap(data);
        try {
            BitSet.valueOf(buffer);
            throw new AssertionError("LongBuffer");
        } catch (IllegalArgumentException expected) {}
        if (buffer.position() != 0) throw new AssertionError("LongBuffer position");
        data[limit] = 0;
        data[limit - 1] = 1;
        if (!BitSet.valueOf(data).get(Integer.MAX_VALUE - 63)) throw new AssertionError("last word");
    }

    static void bytes() {
        int limit = Integer.MAX_VALUE / Byte.SIZE + 1;
        byte[] data = new byte[limit + 1];
        data[limit] = 1;
        try {
            BitSet.valueOf(data);
            throw new AssertionError("byte[]");
        } catch (IllegalArgumentException expected) {}
        ByteBuffer buffer = ByteBuffer.wrap(data);
        try {
            BitSet.valueOf(buffer);
            throw new AssertionError("ByteBuffer");
        } catch (IllegalArgumentException expected) {}
        if (buffer.position() != 0) throw new AssertionError("ByteBuffer position");
        buffer.position(limit);
        if (!BitSet.valueOf(buffer).get(0)) throw new AssertionError("slice");
    }

    public static void main(String[] args) {
        words();
        System.gc();
        bytes();
        System.out.println("JDK-8311905 PASS");
    }
}
