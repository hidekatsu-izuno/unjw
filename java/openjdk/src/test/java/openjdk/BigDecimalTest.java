package openjdk;

import java.math.BigDecimal;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvSource;
import org.junit.jupiter.params.provider.ValueSource;

import static org.junit.jupiter.api.Assertions.*;

class BigDecimalTest {
    // JDK-4108852. BigDecimal.equals checks the scale as well as the value.
    @ParameterizedTest
    @CsvSource({
        "0.000, 0",
        "-53.0400, -53.04",
        "72000, 7.2E+4",
        "98765432101234567890100, 9.87654321012345678901E+22"
    })
    void stripsOnlyTrailingZeros(String input, String expected) {
        assertEquals(new BigDecimal(expected), new BigDecimal(input).stripTrailingZeros());
    }

    // JDK-8211936
    @ParameterizedTest
    @CsvSource({"2147483647.00, 2147483647", "-2147483648, -2147483648", "0E+18, 0"})
    void exactConversionAcceptsIntBoundsAndScaledZero(String input, int expected) {
        assertEquals(expected, new BigDecimal(input).intValueExact());
    }

    @ParameterizedTest
    @ValueSource(strings = {"2147483648", "-2147483649", "1.0001"})
    void exactConversionRejectsOverflowAndFractions(String input) {
        assertThrows(ArithmeticException.class, () -> new BigDecimal(input).intValueExact());
    }
}
