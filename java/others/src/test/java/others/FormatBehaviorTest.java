// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.*;
import java.math.RoundingMode;
import java.text.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static java.nio.charset.StandardCharsets.UTF_8;
import static org.junit.jupiter.api.Assertions.*;

class FormatBehaviorTest {
    @Test
    void invalidPatternsIncludeTheOffendingValueInTheDiagnostic() {
        assertTrue(new DuplicateFormatFlagsException("-").getMessage().contains("-"));
        assertTrue(new FormatFlagsConversionMismatchException("#", 's').getMessage().contains("#"));
        assertTrue(new IllegalFormatCodePointException(0x110000).getMessage().contains("110000"));
        assertTrue(new IllegalFormatFlagsException("+-").getMessage().contains("+-"));
        assertTrue(new IllegalFormatPrecisionException(42).getMessage().contains("42"));
        assertTrue(new IllegalFormatWidthException(27).getMessage().contains("27"));
        assertTrue(new MissingFormatArgumentException("%3$s").getMessage().contains("%3$s"));
        assertTrue(new MissingFormatWidthException("%-s").getMessage().contains("%-s"));
        assertTrue(new UnknownFormatConversionException("Q").getMessage().contains("Q"));
        assertTrue(new UnknownFormatFlagsException("!").getMessage().contains("!"));
    }

    @Test
    void formatterDestinationsUseExplicitCharsetAndLocale() throws Exception {
        try (var fmt = new Formatter()) {
            assertEquals("0042", fmt.format(Locale.ROOT, "%04d", 42).toString());
        }
        var text = new StringBuilder();
        try (var fmt = new Formatter(text)) { fmt.format("%s", "Ω"); }
        assertEquals("Ω", text.toString());
        for (int mode = 0; mode < 4; mode++) {
            var bytes = new ByteArrayOutputStream();
            try (Formatter fmt = switch (mode) {
                case 0 -> new Formatter(new PrintStream(bytes, true));
                case 1 -> new Formatter(bytes);
                case 2 -> new Formatter(bytes, "UTF-8", Locale.ROOT);
                default -> new Formatter(bytes, UTF_8, Locale.ROOT);
            }) {
                fmt.format(Locale.ROOT, "%.2f", 12.5);
            }
            assertEquals("12.50", bytes.toString(UTF_8));
        }
    }

    @Test
    void compactFormattingAppliesFractionRoundingAndStrictParsing() {
        CompactNumberFormat number = (CompactNumberFormat)
                NumberFormat.getCompactNumberInstance(Locale.US, NumberFormat.Style.SHORT);
        number.setMaximumIntegerDigits(3);
        number.setMinimumIntegerDigits(1);
        number.setMaximumFractionDigits(1);
        number.setMinimumFractionDigits(1);
        number.setRoundingMode(RoundingMode.DOWN);
        number.setGroupingSize(3);
        number.setGroupingUsed(false);
        number.setStrict(true);
        assertTrue(number.isStrict());
        assertFalse(number.isParseBigDecimal());
        assertEquals("1.2K", number.format(1299d, new StringBuffer(), new FieldPosition(0)).toString());
        assertEquals("1.2K", number.format((Object) 1299L, new StringBuffer(), new FieldPosition(0)).toString());
        assertEquals('1', number.formatToCharacterIterator(1299).first());
        assertFalse(number.toString().isBlank());
    }

    @Test
    void dateParsingAdvancesOnlyAcrossTheMatchedPortion() {
        DateFormat date = new SimpleDateFormat("yyyy-MM-dd", Locale.ROOT);
        date.setTimeZone(TimeZone.getTimeZone("UTC"));
        var start = new Date(0);
        var position = new FieldPosition(DateFormat.YEAR_FIELD);
        assertEquals("1970-01-01", date.format(start, new StringBuffer(), position).toString());
        assertEquals(4, position.getEndIndex());
        assertEquals("1970-01-01", date.format((Object) start, new StringBuffer(), position).toString());
        var offset = new ParsePosition(1);
        assertEquals(start, date.parseObject(" 1970-01-01 suffix", offset));
        assertEquals(11, offset.getIndex());
        DateFormat copy = (DateFormat) date.clone();
        assertTrue(date.equals(copy));
        assertEquals(date.hashCode(), copy.hashCode());
        copy.setTimeZone(TimeZone.getTimeZone("Asia/Tokyo"));
        assertFalse(date.equals(copy));
    }

    @Test
    void numberFormatCloningSeparatesCurrencyAndGroupingSettings() {
        DecimalFormat original = new DecimalFormat("0.0", DecimalFormatSymbols.getInstance(Locale.US));
        original.setStrict(true);
        original.setCurrency(Currency.getInstance("EUR"));
        assertEquals("EUR", original.getCurrency().getCurrencyCode());
        Format source = original;
        Format copy = (Format) source.clone();
        assertEquals("1234.5", source.format(1234.5, new StringBuffer(), new FieldPosition(0)).toString());
        assertEquals('1', source.formatToCharacterIterator(1234.5).first());
        NumberFormat number = (NumberFormat) copy;
        assertEquals(number.hashCode(), original.hashCode());
        number.setGroupingUsed(true);
        assertFalse(original.isGroupingUsed());
    }

    @Test
    void attributeFilteringLeavesTheTextIntact() {
        AttributedString annotated = new AttributedString("abcd");
        annotated.addAttribute(AttributedCharacterIterator.Attribute.LANGUAGE, Locale.US, 1, 3);
        var iterator = annotated.getIterator(new AttributedCharacterIterator.Attribute[]{
                AttributedCharacterIterator.Attribute.LANGUAGE});
        assertEquals('b', iterator.setIndex(1));
        assertEquals(Locale.US, iterator.getAttribute(AttributedCharacterIterator.Attribute.LANGUAGE));
        assertEquals(3, iterator.getRunLimit());
        var chars = new StringCharacterIterator("abcd", 2);
        assertEquals('c', chars.current());
        assertEquals(chars.hashCode(), ((StringCharacterIterator) chars.clone()).hashCode());
    }
}
