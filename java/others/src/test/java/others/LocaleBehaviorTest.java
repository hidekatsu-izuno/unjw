// SPDX-License-Identifier: Apache-2.0
package others;

import java.text.*;
import java.time.*;
import java.time.chrono.*;
import java.time.format.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class LocaleBehaviorTest {
    @Test void listFormattingAppendsAndParsingHonorsTheInitialOffset() {
        assertTrue(Arrays.asList(ListFormat.getAvailableLocales()).contains(Locale.US));
        ListFormat format = ListFormat.getInstance(Locale.US, ListFormat.Type.STANDARD, ListFormat.Style.FULL);
        var buffer = new StringBuffer("order: ");
        var position = new FieldPosition(0);
        assertSame(buffer, format.format(new Object[]{"a", "b", "c"}, buffer, position));
        assertEquals("order: a, b, and c", buffer.toString());
        var offset = new ParsePosition(7);
        assertEquals(List.of("a", "b", "c"), format.parseObject(buffer.toString(), offset));
        assertEquals(buffer.length(), offset.getIndex());
        assertEquals(-1, offset.getErrorIndex());
        assertTrue(format.toString().contains("and"));
        assertEquals(new ParsePosition(buffer.length()).hashCode(), offset.hashCode());
        assertEquals(new FieldPosition(0).hashCode(), position.hashCode());
        assertThrows(IllegalArgumentException.class, () -> format.format("item", buffer, position));
    }

    @Test void defaultBreakIteratorsAgreeWithTheExplicitDefaultLocale() {
        var locale = Locale.getDefault(Locale.Category.FORMAT);
        var text = "One two. Three!";
        for (var pair : List.of(List.of(BreakIterator.getWordInstance(), BreakIterator.getWordInstance(locale)),
                List.of(BreakIterator.getSentenceInstance(), BreakIterator.getSentenceInstance(locale)))) {
            var expected = pair.getLast();
            var actual = pair.getFirst();
            expected.setText(text);
            actual.setText(text);
            assertEquals(0, actual.first());
            int next;
            do {
                next = expected.next();
                assertEquals(next, actual.next());
            } while (next != BreakIterator.DONE);
            assertEquals(text.length(), actual.last());
        }
        var symbols = new DecimalFormatSymbols();
        assertEquals(DecimalFormatSymbols.getInstance(locale).getDecimalSeparator(), symbols.getDecimalSeparator());
    }

    @Test void clonedCollatorKeepsOrderingButHasIndependentStrength() throws Exception {
        var alphabet = new RuleBasedCollator("< b < a < c");
        var copy = (RuleBasedCollator) alphabet.clone();
        copy.setStrength(Collator.PRIMARY);
        assertNotEquals(copy.getStrength(), alphabet.getStrength());
        assertTrue(copy.compare("b", "a") < 0);
        Collator defaults = Collator.getInstance();
        assertEquals(defaults.compare("a", "b"), defaults.compare((Object) "a", (Object) "b"));
        assertThrows(ClassCastException.class, () -> defaults.compare((Object) 1, (Object) 2));
    }

    @Test void genericZoneNameStaysStableWhenDaylightSavingChanges() {
        var zone = ZoneId.of("America/Los_Angeles");
        var winter = LocalDate.of(2026, 1, 1).atStartOfDay(zone);
        var summer = winter.plusMonths(6);
        var formatter = new DateTimeFormatterBuilder().appendGenericZoneText(TextStyle.FULL).toFormatter(Locale.US);
        assertNotEquals(winter.getOffset(), summer.getOffset());
        assertEquals("Pacific Time", formatter.format(winter));
        assertEquals(formatter.format(winter), formatter.format(summer));
        TimeZone original = TimeZone.getTimeZone(zone);
        var copy = (TimeZone) original.clone();
        copy.setRawOffset(0);
        assertNotEquals(original.getRawOffset(), copy.getRawOffset());
    }

    @Test void eraNamesAgreeWithDatesFormattedInTheirOwnChronologies() {
        var date = LocalDate.of(2026, 1, 1);
        var formatter = new DateTimeFormatterBuilder().appendText(java.time.temporal.ChronoField.ERA, TextStyle.FULL)
                .toFormatter(Locale.US);
        assertEquals(formatter.format(HijrahDate.from(date)), HijrahEra.AH.getDisplayName(TextStyle.FULL, Locale.US));
        assertEquals(formatter.format(MinguoDate.from(date)), MinguoEra.ROC.getDisplayName(TextStyle.FULL, Locale.US));
        assertEquals(formatter.format(ThaiBuddhistDate.from(date)),
                ThaiBuddhistEra.BE.getDisplayName(TextStyle.FULL, Locale.US));
    }
}
