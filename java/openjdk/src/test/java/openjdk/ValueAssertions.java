package openjdk;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.Objects;
import org.junit.jupiter.api.Assertions;

/** Preserve actual-first evaluation and deep array equality in the converted tests. */
public final class ValueAssertions {
    private ValueAssertions() {}

    public static void assertValueEquals(Object actual, Object expected) {
        assertValueEquals(actual, expected, null);
    }

    public static void assertValueEquals(Object actual, Object expected, String message) {
        if (Objects.deepEquals(expected, actual)) return;
        Assertions.assertEquals(expected, actual, message);
    }

    public static void assertValueNotEquals(Object actual, Object expected) {
        assertValueNotEquals(actual, expected, null);
    }

    public static void assertValueNotEquals(Object actual, Object expected, String message) {
        Assertions.assertFalse(Objects.deepEquals(expected, actual), message);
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
