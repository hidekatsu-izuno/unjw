import java.lang.reflect.Field;
import sun.misc.Unsafe;

public final class UnsafeOrderingProbe {
    private static final int ROUNDS = 128;
    private int sequence;
    private long reply;
    private int data;
    private Object token;
    private Throwable failure;

    // Only the Unsafe accesses publish the plain fields. Avoid monitors or
    // latches between publication and consumption that could mask a failure.
    private void exercise(Unsafe u) throws Exception {
        long seq = u.objectFieldOffset(UnsafeOrderingProbe.class.getDeclaredField("sequence"));
        long ack = u.objectFieldOffset(UnsafeOrderingProbe.class.getDeclaredField("reply"));
        Thread reader = new Thread(() -> {
            try {
                for (int i = 1; i <= ROUNDS; i++) {
                    while (u.getIntVolatile(this, seq) != i) Thread.yield();
                    if (data != i * 13 || token != this) throw new AssertionError(i);
                    token = null;
                    data = -i;
                    u.putOrderedLong(this, ack, i);
                }
            } catch (Throwable error) {
                failure = error;
                u.putLongVolatile(this, ack, -1L);
            }
        });
        reader.setDaemon(true);
        reader.start();
        for (int i = 1; i <= ROUNDS; i++) {
            data = i * 13;
            token = this;
            u.putOrderedInt(this, seq, i);
            long deadline = System.nanoTime() + 10_000_000_000L;
            for (;;) {
                long value = u.getLongVolatile(this, ack);
                if (value == i) break;
                if (value < 0) throw new AssertionError(failure);
                if (System.nanoTime() - deadline >= 0) throw new AssertionError("timeout " + i);
                Thread.yield();
            }
            if (data != -i || token != null) throw new AssertionError(i);
        }
        reader.join();
        System.out.println(sequence + " " + reply + " " + data);
    }

    public static void main(String[] args) throws Exception {
        Field field = Unsafe.class.getDeclaredField("theUnsafe");
        field.setAccessible(true);
        new UnsafeOrderingProbe().exercise((Unsafe) field.get(null));
    }
}
