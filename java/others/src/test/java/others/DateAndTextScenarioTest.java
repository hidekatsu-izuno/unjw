// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class DateAndTextScenarioTest {

    @Test
    void caseChoiceFormatFormat10684() throws Exception {
        java.text.ChoiceFormat value = new java.text.ChoiceFormat("0#zero|1#one");
        assertEquals("one", value.format(1L, new StringBuffer(), new java.text.FieldPosition(0)).toString());
    }

    @Test
    void caseChoiceFormatFormat10685() throws Exception {
        java.text.ChoiceFormat value = new java.text.ChoiceFormat("0#zero|1#one");
        assertEquals("one", value.format(2.5d, new StringBuffer(), new java.text.FieldPosition(0)).toString());
    }

    @Test
    void caseChoiceFormatToString10694() throws Exception {
        java.text.ChoiceFormat value = new java.text.ChoiceFormat("0#zero|1#one");
        assertEquals("ChoiceFormat [pattern: \"0.0#zero|1.0#one\"]\n", value.toString());
    }

    @Test
    void caseCollatorCompare10725() throws Exception {
        java.text.Collator value = java.text.Collator.getInstance(Locale.US);
        assertEquals(0, value.compare("one", "one"));
    }

    @Test
    void caseDecimalFormatFormatToCharacterIterator10875() throws Exception {
        java.text.DecimalFormat value = new java.text.DecimalFormat("0.00",java.text.DecimalFormatSymbols.getInstance(Locale.US));
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.formatToCharacterIterator("one"));
    }

    @Test
    void caseDecimalFormatIsStrict10894() throws Exception {
        java.text.DecimalFormat value = new java.text.DecimalFormat("0.00",java.text.DecimalFormatSymbols.getInstance(Locale.US));
        assertEquals(false, value.isStrict());
    }

    @Test
    void caseDecimalFormatToString10901() throws Exception {
        java.text.DecimalFormat value = new java.text.DecimalFormat("0.00",java.text.DecimalFormatSymbols.getInstance(Locale.US));
        assertEquals("DecimalFormat [locale: \"English (United States)\", pattern: \"#0.00\"]\n", value.toString());
    }

    @Test
    void caseDecimalFormatSetMinimumFractionDigits10909() throws Exception {
        java.text.DecimalFormat value = new java.text.DecimalFormat("0.00",java.text.DecimalFormatSymbols.getInstance(Locale.US));
            value.setMinimumFractionDigits(1);
        assertEquals(1, value.getMinimumFractionDigits());
    }

    @Test
    void caseDecimalFormatGetMaximumIntegerDigits10910() throws Exception {
        java.text.DecimalFormat value = new java.text.DecimalFormat("0.00",java.text.DecimalFormatSymbols.getInstance(Locale.US));
        assertEquals(2147483647, value.getMaximumIntegerDigits());
    }

    @Test
    void caseDecimalFormatGetMinimumIntegerDigits10911() throws Exception {
        java.text.DecimalFormat value = new java.text.DecimalFormat("0.00",java.text.DecimalFormatSymbols.getInstance(Locale.US));
        assertEquals(1, value.getMinimumIntegerDigits());
    }

    @Test
    void caseDecimalFormatGetMaximumFractionDigits10912() throws Exception {
        java.text.DecimalFormat value = new java.text.DecimalFormat("0.00",java.text.DecimalFormatSymbols.getInstance(Locale.US));
        assertEquals(2, value.getMaximumFractionDigits());
    }

    @Test
    void caseDecimalFormatGetMinimumFractionDigits10913() throws Exception {
        java.text.DecimalFormat value = new java.text.DecimalFormat("0.00",java.text.DecimalFormatSymbols.getInstance(Locale.US));
        assertEquals(2, value.getMinimumFractionDigits());
    }

    @Test
    void caseDecimalFormatGetRoundingMode10916() throws Exception {
        java.text.DecimalFormat value = new java.text.DecimalFormat("0.00",java.text.DecimalFormatSymbols.getInstance(Locale.US));
        assertEquals(java.math.RoundingMode.HALF_EVEN, value.getRoundingMode());
    }

    @Test
    void caseDecimalFormatSymbolsGetMonetaryGroupingSeparator10955() throws Exception {
        java.text.DecimalFormatSymbols value = java.text.DecimalFormatSymbols.getInstance(Locale.US);
        assertEquals((char) 44, value.getMonetaryGroupingSeparator());
    }

    @Test
    void caseDecimalFormatSymbolsSetMonetaryGroupingSeparator10956() throws Exception {
        java.text.DecimalFormatSymbols value = java.text.DecimalFormatSymbols.getInstance(Locale.US);
            value.setMonetaryGroupingSeparator('A');
        assertEquals((char) 65, value.getMonetaryGroupingSeparator());
    }

    @Test
    void caseFieldPositionGetField10965() throws Exception {
        java.text.FieldPosition value = new java.text.FieldPosition(2);
        assertEquals(2, value.getField());
    }

    @Test
    void caseFieldPositionEquals10970() throws Exception {
        java.text.FieldPosition value = new java.text.FieldPosition(2);
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseFieldPositionToString10972() throws Exception {
        java.text.FieldPosition value = new java.text.FieldPosition(2);
        assertEquals("java.text.FieldPosition[field=2,attribute=null,beginIndex=0,endIndex=0]", value.toString());
    }

    @Test
    void caseMessageFormatGetLocale11014() throws Exception {
        java.text.MessageFormat value = new java.text.MessageFormat("result {0}",Locale.US);
        assertEquals("en_US", value.getLocale().toString());
    }

    @Test
    void caseMessageFormatFormat11025() throws Exception {
        java.text.MessageFormat value = new java.text.MessageFormat("result {0}",Locale.US);
        assertThrows(java.lang.ClassCastException.class, () -> value.format("one", new StringBuffer(), new java.text.FieldPosition(0)).toString());
    }

    @Test
    void caseMessageFormatParseObject11029() throws Exception {
        java.text.MessageFormat value = new java.text.MessageFormat("result {0}",Locale.US);
        assertNull(value.parseObject("one", new java.text.ParsePosition(0)));
    }

    @Test
    void caseMessageFormatToString11033() throws Exception {
        java.text.MessageFormat value = new java.text.MessageFormat("result {0}",Locale.US);
        assertEquals("MessageFormat [locale: \"English (United States)\", pattern: \"result {0}\"]\n", value.toString());
    }

    @Test
    void caseNumberFormatFormat11052() throws Exception {
        java.text.NumberFormat value = java.text.NumberFormat.getInstance(Locale.US);
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.format("one", new StringBuffer(), new java.text.FieldPosition(0)).toString());
    }

    @Test
    void caseNumberFormatParseObject11053() throws Exception {
        java.text.NumberFormat value = java.text.NumberFormat.getInstance(Locale.US);
        assertNull(value.parseObject("one", new java.text.ParsePosition(0)));
    }

    @Test
    void caseNumberFormatFormat11056() throws Exception {
        java.text.NumberFormat value = java.text.NumberFormat.getInstance(Locale.US);
        assertEquals("2.5", value.format(2.5d, new StringBuffer(), new java.text.FieldPosition(0)).toString());
    }

    @Test
    void caseNumberFormatFormat11057() throws Exception {
        java.text.NumberFormat value = java.text.NumberFormat.getInstance(Locale.US);
        assertEquals("1", value.format(1L, new StringBuffer(), new java.text.FieldPosition(0)).toString());
    }

    @Test
    void caseNumberFormatEquals11078() throws Exception {
        java.text.NumberFormat value = java.text.NumberFormat.getInstance(Locale.US);
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseNumberFormatSetMaximumIntegerDigits11083() throws Exception {
        java.text.NumberFormat value = java.text.NumberFormat.getInstance(Locale.US);
            value.setMaximumIntegerDigits(1);
        assertEquals(1, value.getMaximumIntegerDigits());
    }

    @Test
    void caseNumberFormatSetMinimumIntegerDigits11085() throws Exception {
        java.text.NumberFormat value = java.text.NumberFormat.getInstance(Locale.US);
            value.setMinimumIntegerDigits(1);
        assertEquals(1, value.getMinimumIntegerDigits());
    }

    @Test
    void caseParsePositionEquals11124() throws Exception {
        java.text.ParsePosition value = new java.text.ParsePosition(2);
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseSimpleDateFormatFormatToCharacterIterator11145() throws Exception {
        java.text.SimpleDateFormat value = new java.text.SimpleDateFormat("yyyy-MM-dd",Locale.US);
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.formatToCharacterIterator("one"));
    }

    @Test
    void caseSimpleDateFormatToString11155() throws Exception {
        java.text.SimpleDateFormat value = new java.text.SimpleDateFormat("yyyy-MM-dd",Locale.US);
        assertEquals("SimpleDateFormat [locale: \"English (United States)\", pattern: \"yyyy-MM-dd\"]\n", value.toString());
    }

    @Test
    void caseDurationAddTo11286() throws Exception {
        java.time.Duration value = java.time.Duration.ofSeconds(-1,500000000);
        assertThrows(java.time.temporal.UnsupportedTemporalTypeException.class, () -> value.addTo(java.time.LocalDate.of(2024, 3, 1)));
    }

    @Test
    void caseDurationSubtractFrom11287() throws Exception {
        java.time.Duration value = java.time.Duration.ofSeconds(-1,500000000);
        assertThrows(java.time.temporal.UnsupportedTemporalTypeException.class, () -> value.subtractFrom(java.time.LocalDate.of(2024, 3, 1)));
    }

    @Test
    void caseLocalTimeRange11527() throws Exception {
        java.time.LocalTime value = java.time.LocalTime.NOON;
        assertThrows(java.time.temporal.UnsupportedTemporalTypeException.class, () -> value.range(java.time.temporal.ChronoField.DAY_OF_MONTH));
    }

    @Test
    void caseOffsetTimeRange11727() throws Exception {
        java.time.OffsetTime value = java.time.OffsetTime.of(java.time.LocalTime.NOON, java.time.ZoneOffset.UTC);
        assertThrows(java.time.temporal.UnsupportedTemporalTypeException.class, () -> value.range(java.time.temporal.ChronoField.DAY_OF_MONTH));
    }

    @Test
    void caseOffsetTimePlus11746() throws Exception {
        java.time.OffsetTime value = java.time.OffsetTime.of(java.time.LocalTime.NOON, java.time.ZoneOffset.UTC);
        assertThrows(java.time.temporal.UnsupportedTemporalTypeException.class, () -> value.plus(1L, java.time.temporal.ChronoUnit.DAYS));
    }

    @Test
    void caseYearRange11822() throws Exception {
        java.time.Year value = java.time.Year.of(2024);
        assertThrows(java.time.temporal.UnsupportedTemporalTypeException.class, () -> value.range(java.time.temporal.ChronoField.DAY_OF_MONTH));
    }

    @Test
    void caseYearMonthRange11861() throws Exception {
        java.time.YearMonth value = java.time.YearMonth.of(2024,2);
        assertThrows(java.time.temporal.UnsupportedTemporalTypeException.class, () -> value.range(java.time.temporal.ChronoField.DAY_OF_MONTH));
    }

    @Test
    void caseChronoLocalDateTimeToString12074() throws Exception {
        java.time.chrono.ChronoLocalDateTime value = java.time.chrono.JapaneseDate.of(2024,2,29).atTime(java.time.LocalTime.NOON);
        assertEquals("Japanese Reiwa 6-02-29T12:00", value.toString());
    }

    @Test
    void caseChronoZonedDateTimeFormat12117() throws Exception {
        java.time.chrono.ChronoZonedDateTime value = java.time.chrono.JapaneseDate.of(2024,2,29).atTime(java.time.LocalTime.NOON).atZone(java.time.ZoneOffset.UTC);
        assertEquals("2024-02-29Z", value.format(java.time.format.DateTimeFormatter.ISO_DATE));
    }

    @Test
    void caseChronoZonedDateTimeToString12126() throws Exception {
        java.time.chrono.ChronoZonedDateTime value = java.time.chrono.JapaneseDate.of(2024,2,29).atTime(java.time.LocalTime.NOON).atZone(java.time.ZoneOffset.UTC);
        assertEquals("Japanese Reiwa 6-02-29T12:00Z", value.toString());
    }

    @Test
    void caseJapaneseEraGetDisplayName12314() throws Exception {
        java.time.chrono.JapaneseEra value = java.time.chrono.JapaneseEra.REIWA;
        assertEquals("Reiwa", value.getDisplayName(java.time.format.TextStyle.SHORT, Locale.US));
    }

    @Test
    void caseMinguoDateGetLong12351() throws Exception {
        java.time.chrono.MinguoDate value = java.time.chrono.MinguoDate.of(113,2,29);
        assertEquals(29L, value.getLong(java.time.temporal.ChronoField.DAY_OF_MONTH));
    }

    @Test
    void caseMinguoDateMinus12357() throws Exception {
        java.time.chrono.MinguoDate value = java.time.chrono.MinguoDate.of(113,2,29);
        assertEquals("Minguo ROC 113-02-28", value.minus(1L, java.time.temporal.ChronoUnit.DAYS).toString());
    }

    @Test
    void caseMinguoDateToEpochDay12360() throws Exception {
        java.time.chrono.MinguoDate value = java.time.chrono.MinguoDate.of(113,2,29);
        assertEquals(19782L, value.toEpochDay());
    }

    @Test
    void caseThaiBuddhistDateGetLong12404() throws Exception {
        java.time.chrono.ThaiBuddhistDate value = java.time.chrono.ThaiBuddhistDate.of(2567,2,29);
        assertEquals(29L, value.getLong(java.time.temporal.ChronoField.DAY_OF_MONTH));
    }

    @Test
    void caseThaiBuddhistDateToEpochDay12413() throws Exception {
        java.time.chrono.ThaiBuddhistDate value = java.time.chrono.ThaiBuddhistDate.of(2567,2,29);
        assertEquals(19782L, value.toEpochDay());
    }
}
