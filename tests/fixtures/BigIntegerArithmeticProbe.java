import java.math.BigInteger;
import java.math.BigDecimal;
import java.math.MathContext;
import java.math.RoundingMode;
import java.util.Arrays;

public final class BigIntegerArithmeticProbe {
    private static void check(BigInteger n) {
        byte[] bytes = n.toByteArray();
        if (!n.equals(new BigInteger(bytes))) throw new AssertionError(n);
        System.out.println(n + ":" + n.bitLength() + ":" + n.bitCount() + ":"
            + n.getLowestSetBit() + ":" + n.longValue() + ":" + n.hashCode()
            + ":" + Float.floatToIntBits(n.floatValue())
            + ":" + Double.doubleToLongBits(n.doubleValue())
            + ":" + Arrays.toString(bytes));
        for (int radix : new int[]{2, 3, 10, 16, 36}) {
            String s = n.toString(radix);
            if (!n.equals(new BigInteger(s, radix))) throw new AssertionError(s);
            System.out.println(s);
        }
        for (int i : new int[]{0, 31, 32, 63, 64, 129}) {
            System.out.println(n.testBit(i) + ":" + n.setBit(i) + ":" + n.clearBit(i)
                + ":" + n.flipBit(i) + ":" + n.shiftRight(i) + ":" + n.shiftLeft(-i));
        }
        BigInteger m = new BigInteger("-4294967301");
        System.out.println(n.and(m) + ":" + n.or(m) + ":" + n.xor(m) + ":" + n.andNot(m)
            + ":" + n.not() + ":" + n.gcd(m) + ":" + Arrays.toString(n.divideAndRemainder(m)));
        System.out.println(n.modPow(BigInteger.valueOf(13), BigInteger.valueOf(30)));
        try {
            System.out.println(n.modPow(BigInteger.valueOf(-3), BigInteger.valueOf(30)));
        } catch (ArithmeticException e) {
            System.out.println(e.getClass().getName());
        }
        BigDecimal decimal = new BigDecimal(n, 4);
        for (RoundingMode rounding : RoundingMode.values()) {
            try {
                System.out.println(decimal.divide(new BigDecimal("-0.08"), new MathContext(6, rounding)));
            } catch (ArithmeticException e) {
                System.out.println(e.getClass().getName());
            }
        }
    }

    public static void main(String[] args) {
        for (String s : new String[]{"0", "1", "-1", "-128", "１２３４５", "-000０",
                "-9223372036854775808", "18446744073709551615", "-18446744073709551616",
                "340282366920938463463374607431768211457",
                "-123456789012345678901234567890123456789012345678901234567890"}) {
            check(new BigInteger(s));
        }
        System.out.println(BigInteger.valueOf(Long.MIN_VALUE));
        System.out.println(BigDecimal.ZERO.pow(7));
        System.out.println(new BigDecimal("-100.00").divide(new BigDecimal("-0.125")));
    }
}
