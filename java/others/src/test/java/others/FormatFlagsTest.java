// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.Formattable;
import java.util.FormattableFlags;
import java.util.Formatter;
import java.util.FormatterClosedException;
import java.util.Locale;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvSource;

import static org.junit.jupiter.api.Assertions.*;

class FormatFlagsTest {
    @ParameterizedTest
    @CsvSource({"%s,0,-1,-1", "%-6s,1,6,-1", "%S,2,-1,-1", "%#s,4,-1,-1", "%-#9.3S,7,9,3"})
    void formatterPassesFlagsWidthAndPrecision(String format, int mask, int width, int precision) {
        Formattable value = (formatter, flags, w, p) -> {
            assertEquals(mask, flags);
            assertEquals(width, w);
            assertEquals(precision, p);
            assertEquals(format.contains("-"), (flags & FormattableFlags.LEFT_JUSTIFY) != 0);
            assertEquals(format.endsWith("S"), (flags & FormattableFlags.UPPERCASE) != 0);
            assertEquals(format.contains("#"), (flags & FormattableFlags.ALTERNATE) != 0);
            formatter.format("called");
        };
        assertEquals("called", String.format(Locale.ROOT, format, value));
    }

    @Test
    void closeIsIdempotentAndPreventsReuse() {
        Formatter formatter = new Formatter(Locale.ROOT);
        formatter.format("%d", 42);
        formatter.flush();
        assertEquals("42", formatter.toString());
        formatter.close();
        formatter.close();
        assertThrows(FormatterClosedException.class, formatter::flush);
        assertThrows(FormatterClosedException.class, () -> formatter.format("x"));
    }
}
