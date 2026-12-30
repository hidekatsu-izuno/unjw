import java.io.*;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.util.Arrays;

public class SerializedBigNumbersProbe {
    private static final class IntegerChild extends BigInteger {
        private static final long serialVersionUID = 1L;
        int id = 42;
        IntegerChild(BigInteger value) { super(value.toByteArray()); }
        private Object writeReplace() { return this; }
    }

    private static final class DecimalChild extends BigDecimal {
        private static final long serialVersionUID = 2L;
        String label = "child";
        DecimalChild(BigInteger value, int scale) { super(value, scale); }
    }

    private static void check(Number value) throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(value);
            out.writeObject(value);
        }
        System.out.println(Arrays.toString(bytes.toByteArray()));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            Object copy = in.readObject();
            if (copy.getClass() != value.getClass() || !value.equals(copy)
                    || value.hashCode() != copy.hashCode() || copy != in.readObject()) {
                throw new AssertionError("number round trip");
            }
            if (copy instanceof BigDecimal decimal
                    && (decimal.scale() != ((BigDecimal) value).scale()
                        || decimal.unscaledValue().getClass() != BigInteger.class
                        || !decimal.unscaledValue().equals(((BigDecimal) value).unscaledValue()))) {
                throw new AssertionError("decimal components");
            }
            if (copy instanceof IntegerChild integer && integer.id != 42
                    || copy instanceof DecimalChild child && !"child".equals(child.label)) {
                throw new AssertionError("subclass state");
            }
        }
    }

    public static void main(String[] args) throws Exception {
        BigInteger large = new BigInteger("9223372036854775808");
        check(BigInteger.ZERO);
        check(BigInteger.valueOf(-127));
        check(BigInteger.valueOf(128));
        check(large.negate());
        check(new IntegerChild(large));
        check(BigDecimal.ZERO);
        check(new BigDecimal(new IntegerChild(BigInteger.ONE), 2));
        check(new BigDecimal(large, Integer.MIN_VALUE));
        check(new BigDecimal(large.negate(), Integer.MAX_VALUE));
        check(new DecimalChild(large, -3));
    }
}
