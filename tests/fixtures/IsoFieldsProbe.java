import java.time.*;
import java.time.chrono.*;
import java.time.format.ResolverStyle;
import java.time.temporal.*;
import java.util.*;

import static java.time.temporal.IsoFields.*;

public class IsoFieldsProbe {
    static final TemporalField[] FIELDS = {
        DAY_OF_QUARTER, QUARTER_OF_YEAR, WEEK_OF_WEEK_BASED_YEAR, WEEK_BASED_YEAR
    };

    static void resolve(boolean week, long year, long other, long value, ResolverStyle style) {
        Map<TemporalField,Long> values = new HashMap<>();
        TemporalField target = week ? WEEK_OF_WEEK_BASED_YEAR : DAY_OF_QUARTER;
        values.put(target, value);
        values.put(week ? WEEK_BASED_YEAR : ChronoField.YEAR, year);
        values.put(week ? ChronoField.DAY_OF_WEEK : QUARTER_OF_YEAR, other);
        try {
            System.out.println(target.resolve(values, LocalDate.ofEpochDay(0), style));
        } catch (DateTimeException | ArithmeticException ex) {
            System.out.println(ex.getClass().getName() + "/" + ex.getMessage());
        }
        System.out.println(values.size());
    }

    public static void main(String[] args) {
        LocalDate leap = LocalDate.of(2024, 2, 29);
        LocalDate first = LocalDate.of(2021, 1, 1);
        for (TemporalUnit unit : new TemporalUnit[] {WEEK_BASED_YEARS, QUARTER_YEARS}) {
            for (Temporal temporal : new Temporal[] {
                    leap, LocalTime.NOON, ThaiBuddhistDate.from(leap), HijrahDate.from(leap)}) {
                System.out.println(unit + "/" + unit.isSupportedBy(temporal));
            }
        }
        for (ChronoLocalDate date : new ChronoLocalDate[] {
                JapaneseDate.from(leap), MinguoDate.from(leap), ThaiBuddhistDate.from(leap)}) {
            if (date.isSupported(WEEK_BASED_YEAR)) {
                ValueRange years = date.range(WEEK_BASED_YEAR);
                System.out.println(years);
                for (long year : new long[] {years.getMinimum(), years.getMaximum()}) {
                    System.out.println(date.with(WEEK_BASED_YEAR, year).getLong(WEEK_BASED_YEAR));
                }
            }
        }
        for (TemporalField f : FIELDS) {
            System.out.println(f + "/" + f.getBaseUnit() + "/" + f.getRangeUnit() + "/" + f.range());
            System.out.println(f.getDisplayName(Locale.US) + "/" + f.getDisplayName(Locale.JAPAN));
            System.out.println(f.isDateBased() + "/" + f.isTimeBased());
            for (TemporalAccessor t : new TemporalAccessor[]{leap, YearMonth.of(2021, 2), Month.MARCH,
                    LocalTime.NOON, JapaneseDate.from(leap), HijrahDate.from(leap)}) {
                System.out.println(f.isSupportedBy(t));
            }
            try { f.getFrom(LocalTime.NOON); throw new AssertionError(); }
            catch (UnsupportedTemporalTypeException ex) { System.out.println(ex.getMessage()); }
            try { leap.with(f, Long.MAX_VALUE); throw new AssertionError(); }
            catch (DateTimeException ex) { System.out.println(ex.getMessage()); }
            for (LocalDate d : new LocalDate[]{LocalDate.MIN, LocalDate.MAX, LocalDate.ofEpochDay(0),
                    first, leap, LocalDate.of(2018, 12, 31), LocalDate.of(2020, 12, 31)}) {
                System.out.println(d + "/" + d.get(f) + "/" + d.range(f));
            }
        }
        for (int year : new int[]{1900, 2000, 2023, 2024}) {
            for (int month = 1; month <= 12; month++) {
                LocalDate date = YearMonth.of(year, month).atEndOfMonth();
                System.out.println(date.get(DAY_OF_QUARTER) + "/" + date.range(DAY_OF_QUARTER)
                        + "/" + date.get(QUARTER_OF_YEAR) + "/" + date.get(WEEK_OF_WEEK_BASED_YEAR));
            }
        }
        System.out.println(YearMonth.of(2022, 2).with(QUARTER_OF_YEAR, 4));
        System.out.println(leap.with(DAY_OF_QUARTER, 92));
        System.out.println(first.with(WEEK_OF_WEEK_BASED_YEAR, 1));
        System.out.println(first.atTime(12, 34).with(WEEK_BASED_YEAR, 2021));
        System.out.println(leap.with(QUARTER_OF_YEAR, 2));
        for (ResolverStyle style : ResolverStyle.values()) {
            resolve(false, 2024, 1, 91, style);
            resolve(false, 2023, 1, 91, style);
            resolve(false, 2024, 5, 0, style);
            resolve(true, 2020, 5, 53, style);
            resolve(true, 2021, 1, 53, style);
            resolve(true, 2021, 0, 0, style);
            resolve(true, 2021, 9, 2, style);
        }
    }
}
