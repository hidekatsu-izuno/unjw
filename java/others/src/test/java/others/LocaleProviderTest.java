// SPDX-License-Identifier: Apache-2.0
package others;

import java.text.*;
import java.text.spi.*;
import java.util.*;
import java.util.spi.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class LocaleProviderTest {
    static Locale[] locales() { return new Locale[]{Locale.US}; }

    static class Catalog extends LocaleServiceProvider {
        Catalog() { super(); }
        public Locale[] getAvailableLocales() { return locales(); }
    }

    @Test void supportIgnoresExtensionsButPreservesCountry() {
        LocaleServiceProvider catalog = new Catalog();
        assertArrayEquals(locales(), catalog.getAvailableLocales());
        assertTrue(catalog.isSupportedLocale(Locale.forLanguageTag("en-US-u-nu-thai")));
        assertFalse(catalog.isSupportedLocale(Locale.UK));
        assertThrows(NullPointerException.class, () -> catalog.isSupportedLocale(null));
    }

    static class Boundaries extends BreakIteratorProvider {
        Boundaries() { super(); }
        public Locale[] getAvailableLocales() { return locales(); }
        public BreakIterator getCharacterInstance(Locale l) { return BreakIterator.getCharacterInstance(l); }
        public BreakIterator getWordInstance(Locale l) { return BreakIterator.getWordInstance(l); }
        public BreakIterator getLineInstance(Locale l) { return BreakIterator.getLineInstance(l); }
        public BreakIterator getSentenceInstance(Locale l) { return BreakIterator.getSentenceInstance(l); }
    }

    @Test void boundaryTypeDeterminesWhetherTrailingSpaceBelongsToFirstSegment() {
        BreakIteratorProvider provider = new Boundaries();
        var word = provider.getWordInstance(Locale.US);
        var line = provider.getLineInstance(Locale.US);
        var sentence = provider.getSentenceInstance(Locale.US);
        for (var it : List.of(word, line, sentence)) it.setText("Try this. Next.");
        assertEquals(3, word.next());
        assertEquals(4, line.next());
        assertEquals(10, sentence.next());
        assertFalse(sentence.isBoundary(9));
        assertEquals(10, sentence.following(8));
    }

    static class Dates extends DateFormatProvider {
        Dates() { super(); }
        public Locale[] getAvailableLocales() { return locales(); }
        public DateFormat getDateInstance(int s, Locale l) { return DateFormat.getDateInstance(s, l); }
        public DateFormat getTimeInstance(int s, Locale l) { return DateFormat.getTimeInstance(s, l); }
        public DateFormat getDateTimeInstance(int d, int t, Locale l) {
            return DateFormat.getDateTimeInstance(d, t, l);
        }
    }

    static class Months extends DateFormatSymbolsProvider {
        Months() { super(); }
        public Locale[] getAvailableLocales() { return locales(); }
        public DateFormatSymbols getInstance(Locale l) { return DateFormatSymbols.getInstance(l); }
    }

    @Test void dateAndTimeRespectIndependentZonesAndCloning() {
        DateFormatProvider dates = new Dates();
        var date = dates.getDateInstance(DateFormat.LONG, Locale.US);
        var time = dates.getTimeInstance(DateFormat.SHORT, Locale.US);
        date.setTimeZone(TimeZone.getTimeZone("UTC"));
        time.setTimeZone(TimeZone.getTimeZone("GMT+05:30"));
        var copy = (DateFormat) date.clone();
        copy.setTimeZone(TimeZone.getTimeZone("GMT-01:00"));
        DateFormatSymbolsProvider months = new Months();
        assertEquals("January", months.getInstance(Locale.US).getMonths()[0]);
        assertEquals("January 1, 1970", date.format(new Date(0)));
        assertEquals("December 31, 1969", copy.format(new Date(0)));
        assertEquals("5:30 AM", time.format(new Date(0)).replace('\u202f', ' '));
    }

    static class Numbers extends NumberFormatProvider {
        Numbers() { super(); }
        public Locale[] getAvailableLocales() { return locales(); }
        public NumberFormat getNumberInstance(Locale l) { return NumberFormat.getNumberInstance(l); }
        public NumberFormat getIntegerInstance(Locale l) { return NumberFormat.getIntegerInstance(l); }
        public NumberFormat getCurrencyInstance(Locale l) { return NumberFormat.getCurrencyInstance(l); }
        public NumberFormat getPercentInstance(Locale l) { return NumberFormat.getPercentInstance(l); }
    }

    static class Symbols extends DecimalFormatSymbolsProvider {
        Symbols() { super(); }
        public Locale[] getAvailableLocales() { return locales(); }
        public DecimalFormatSymbols getInstance(Locale l) { return DecimalFormatSymbols.getInstance(l); }
    }

    static class Money extends CurrencyNameProvider {
        Money() { super(); }
        public Locale[] getAvailableLocales() { return locales(); }
        public String getSymbol(String code, Locale l) { return Currency.getInstance(code).getSymbol(l); }
    }

    @Test void monetarySeparatorsAndFieldIndicesAgreeWithFormattedOutput() {
        CurrencyNameProvider money = new Money();
        DecimalFormatSymbolsProvider symbols = new Symbols();
        NumberFormatProvider numbers = new Numbers();
        var output = new StringBuffer("USD ");
        var fraction = new FieldPosition(NumberFormat.Field.FRACTION);
        numbers.getCurrencyInstance(Locale.US).format(1234.5, output, fraction);
        assertEquals("USD $1,234.50", output.toString());
        assertEquals(money.getSymbol("USD", Locale.US), output.substring(4, 5));
        assertEquals(symbols.getInstance(Locale.US).getMonetaryDecimalSeparator(),
                output.charAt(fraction.getBeginIndex() - 1));
        assertEquals("50", output.substring(fraction.getBeginIndex(), fraction.getEndIndex()));
    }

    static class Names extends LocaleNameProvider {
        Names() { super(); }
        public Locale[] getAvailableLocales() { return locales(); }
        public String getDisplayCountry(String c, Locale l) {
            return new Locale.Builder().setRegion(c).build().getDisplayCountry(l);
        }
        public String getDisplayLanguage(String c, Locale l) { return Locale.of(c).getDisplayLanguage(l); }
        public String getDisplayVariant(String c, Locale l) { return Locale.of("en", "US", c).getDisplayVariant(l); }
    }

    static class Zones extends TimeZoneNameProvider {
        Zones() { super(); }
        public Locale[] getAvailableLocales() { return locales(); }
        public String getDisplayName(String id, boolean dst, int style, Locale l) {
            return TimeZone.getTimeZone(id).getDisplayName(dst, style, l);
        }
    }

    @Test void nameLookupDistinguishesRegionVariantAndSummerTime() {
        LocaleNameProvider names = new Names();
        assertEquals("French", names.getDisplayLanguage("fr", Locale.US));
        assertEquals("Japan", names.getDisplayCountry("JP", Locale.US));
        assertEquals("Computer", names.getDisplayVariant("POSIX", Locale.US));
        TimeZoneNameProvider zones = new Zones();
        assertEquals("PST", zones.getDisplayName("America/Los_Angeles", false, TimeZone.SHORT, Locale.US));
        assertEquals("PDT", zones.getDisplayName("America/Los_Angeles", true, TimeZone.SHORT, Locale.US));
    }

    static class Weeks extends CalendarDataProvider {
        Weeks() { super(); }
        public Locale[] getAvailableLocales() { return locales(); }
        public int getFirstDayOfWeek(Locale l) { return Calendar.getInstance(l).getFirstDayOfWeek(); }
        public int getMinimalDaysInFirstWeek(Locale l) { return Calendar.getInstance(l).getMinimalDaysInFirstWeek(); }
    }

    static class Weekdays extends CalendarNameProvider {
        Weekdays() { super(); }
        public Locale[] getAvailableLocales() { return locales(); }
        public String getDisplayName(String type, int field, int value, int style, Locale l) {
            Calendar date = Calendar.getInstance(l);
            date.set(field, value);
            return date.getDisplayName(field, style, l);
        }
        public Map<String, Integer> getDisplayNames(String type, int field, int style, Locale l) {
            return Calendar.getInstance(l).getDisplayNames(field, style, l);
        }
    }

    @Test void firstDayCanBeRecoveredFromItsShortName() {
        CalendarDataProvider weeks = new Weeks();
        CalendarNameProvider days = new Weekdays();
        int first = weeks.getFirstDayOfWeek(Locale.US);
        String name = days.getDisplayName("gregory", Calendar.DAY_OF_WEEK, first, Calendar.SHORT, Locale.US);
        assertEquals("Sun", name);
        assertEquals(first, days.getDisplayNames("gregory", Calendar.DAY_OF_WEEK, Calendar.SHORT, Locale.US).get(name));
    }
}
