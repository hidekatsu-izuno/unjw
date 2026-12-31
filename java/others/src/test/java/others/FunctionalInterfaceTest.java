// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.function.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class FunctionalInterfaceTest {
    @Test
    void primitivePredicatesShortCircuit() {
        IntPredicate zero = x -> x == 0;
        IntPredicate reciprocal = x -> 10 / x > 1;
        assertTrue(zero.or(reciprocal).test(0));
        assertFalse(zero.negate().test(0));
        assertTrue(zero.or(reciprocal).test(3));
        LongPredicate positive = value -> value > 0;
        assertFalse(positive.and(value -> 10 / value > 1).test(0));
        DoublePredicate finite = Double::isFinite;
        assertTrue(finite.negate().test(Double.NaN));
        assertFalse(finite.and(x -> { throw new AssertionError(); }).test(Double.POSITIVE_INFINITY));
        assertThrows(NullPointerException.class, () -> positive.and(null));
    }

    @Test
    void primitiveAdaptersPreserveWidthAndSignedZero() {
        IntSupplier start = () -> Integer.MAX_VALUE;
        IntToLongFunction widen = x -> (long) x + 1;
        LongSupplier wide = () -> widen.applyAsLong(start.getAsInt());
        LongToIntFunction narrow = Math::toIntExact;
        LongToDoubleFunction asDouble = x -> x;
        DoubleToLongFunction integral = x -> (long) x;
        DoubleToIntFunction sign = x -> Double.compare(x, 0.0);
        IntToDoubleFunction negative = x -> -(double) x;
        DoubleSupplier signedZero = () -> negative.applyAsDouble(0);
        assertEquals(2147483648L, wide.getAsLong());
        assertThrows(ArithmeticException.class, () -> narrow.applyAsInt(wide.getAsLong()));
        assertEquals(2147483648L, integral.applyAsLong(asDouble.applyAsDouble(wide.getAsLong())));
        assertEquals(-1, sign.applyAsInt(signedZero.getAsDouble()));
    }

    @Test
    void primitiveFunctionsAndConsumersPassTheOriginalReceiver() {
        StringBuilder text = new StringBuilder();
        IntFunction<String> decimal = Integer::toString;
        LongFunction<String> hex = Long::toHexString;
        DoubleFunction<String> fraction = Double::toString;
        ObjIntConsumer<StringBuilder> integer = (b, v) -> b.append(decimal.apply(v));
        ObjLongConsumer<StringBuilder> bits = (b, v) -> b.append(hex.apply(v));
        ObjDoubleConsumer<StringBuilder> number = (b, v) -> b.append(fraction.apply(v));
        integer.accept(text, -2);
        bits.accept(text, 255);
        number.accept(text, 0.5);
        assertEquals("-2ff0.5", text.toString());
    }

    @Test
    void primitiveBinaryFunctionsKeepArgumentOrder() {
        DoubleBinaryOperator divide = (a, b) -> a / b;
        LongBinaryOperator subtract = (a, b) -> a - b;
        ToLongFunction<String> parseLong = Long::parseLong;
        ToDoubleFunction<String> parseDouble = Double::parseDouble;
        ToDoubleBiFunction<String, String> ratio =
                (a, b) -> divide.applyAsDouble(parseDouble.applyAsDouble(a), parseDouble.applyAsDouble(b));
        ToLongBiFunction<String, String> difference =
                (a, b) -> subtract.applyAsLong(parseLong.applyAsLong(a), parseLong.applyAsLong(b));
        ToIntBiFunction<String, String> compare = String::compareTo;
        assertEquals(0.25, ratio.applyAsDouble("2", "8"));
        assertEquals(-4294967296L, difference.applyAsLong("0", "4294967296"));
        assertTrue(compare.applyAsInt("a", "z") < 0);
    }
}
