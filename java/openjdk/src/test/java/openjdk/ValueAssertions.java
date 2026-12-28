package openjdk;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.Objects;
import org.junit.jupiter.api.Assertions;

/** Preserve actual-first evaluation and deep array equality in the converted tests. */
public final class ValueAssertions {
    private ValueAssertions() {}

    private static boolean integral(Object n) {
        return n instanceof Byte || n instanceof Short || n instanceof Integer || n instanceof Long;
    }

    private static boolean equalValues(Object actual, Object expected) {
        if (integral(actual) && integral(expected)) {
            return ((Number) actual).longValue() == ((Number) expected).longValue();
        }
        return Objects.deepEquals(expected, actual);
    }

    public static void assertValueEquals(Object actual, Object expected) {
        assertValueEquals(actual, expected, null);
    }

    public static void assertValueEquals(Object actual, Object expected, String message) {
        if (equalValues(actual, expected)) return;
        Assertions.assertEquals(expected, actual, message);
    }

    public static void assertValueNotEquals(Object actual, Object expected) {
        assertValueNotEquals(actual, expected, null);
    }

    public static void assertValueNotEquals(Object actual, Object expected, String message) {
        Assertions.assertFalse(equalValues(actual, expected), message);
    }

    public static void assertUnorderedEquals(Object[] actual, Object[] expected) {
        Assertions.assertEquals(expected.length, actual.length);
        var remaining = new ArrayList<>(Arrays.asList(actual));
        for (Object value : expected) {
            Assertions.assertTrue(remaining.remove(value), () -> "Missing value " + value);
        }
    }

    public static void assertValueEquals(double actual, double expected, double delta) {
        Assertions.assertEquals(expected, actual, delta);
    }

    public static void assertValueEquals(double actual, double expected, double delta, String message) {
        Assertions.assertEquals(expected, actual, delta, message);
    }
}
