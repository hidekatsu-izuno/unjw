import java.io.*;
import java.util.Base64;
import java.util.concurrent.atomic.*;

public class AtomicStreamProbe {
    private static void checkAdders(long whole, double fraction) throws Exception {
        LongAdder longs = new LongAdder();
        DoubleAdder doubles = new DoubleAdder();
        longs.add(whole);
        doubles.add(fraction);
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(longs);
            out.writeObject(doubles);
            out.writeObject(longs);
        }
        System.out.println(Base64.getEncoder().encodeToString(bytes.toByteArray()));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            LongAdder lc = (LongAdder) in.readObject();
            DoubleAdder dc = (DoubleAdder) in.readObject();
            if (lc == longs || dc == doubles || in.readObject() != lc
                    || lc.sumThenReset() != whole || dc.sumThenReset() != fraction
                    || lc.sum() != 0 || dc.sum() != 0.0
                    || longs.sum() != whole || doubles.sum() != fraction)
                throw new AssertionError();
        }
    }

    public static void main(String[] args) throws Exception {
        checkAdders(0, 0.0);
        checkAdders(Long.MIN_VALUE + 5, -22.75);
        AtomicLong number = new AtomicLong(Long.MIN_VALUE + 13);
        AtomicIntegerArray ints = new AtomicIntegerArray(new int[] {1, -2, Integer.MAX_VALUE});
        AtomicLongArray longs = new AtomicLongArray(new long[] {Long.MIN_VALUE, 0, Long.MAX_VALUE});
        AtomicReference<AtomicLong> reference = new AtomicReference<>(number);
        AtomicReferenceArray<Object> refs = new AtomicReferenceArray<>(3);
        refs.set(0, number);
        refs.set(2, number);

        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(number);
            out.writeObject(ints);
            out.writeObject(longs);
            out.writeObject(reference);
            out.writeObject(refs);
            out.writeObject(new AtomicReference<>());
        }
        System.out.println(Base64.getEncoder().encodeToString(bytes.toByteArray()));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            AtomicLong copy = (AtomicLong) in.readObject();
            AtomicIntegerArray ic = (AtomicIntegerArray) in.readObject();
            AtomicLongArray lc = (AtomicLongArray) in.readObject();
            AtomicReference<?> rc = (AtomicReference<?>) in.readObject();
            AtomicReferenceArray<?> ac = (AtomicReferenceArray<?>) in.readObject();
            if (copy == number || copy.get() != number.get() || rc.get() != copy
                    || ac.length() != 3 || ac.get(0) != copy || ac.get(1) != null || ac.get(2) != copy
                    || ((AtomicReference<?>) in.readObject()).get() != null)
                throw new AssertionError();
            if (ic.length() != ints.length() || lc.length() != longs.length())
                throw new AssertionError();
            for (int i = 0; i < ic.length(); i++) {
                if (ic.getAndSet(i, 9) != ints.get(i) || lc.getAndSet(i, 9) != longs.get(i))
                    throw new AssertionError();
            }
        }
    }
}
