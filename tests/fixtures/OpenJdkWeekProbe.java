import java.time.chrono.JapaneseChronology;
import java.time.chrono.JapaneseDate;
import java.time.format.DateTimeFormatter;
import java.time.temporal.ChronoField;
import java.util.Calendar;
import java.util.GregorianCalendar;
import java.util.Locale;
import java.util.TimeZone;

public class OpenJdkWeekProbe {
    static void check(int id, boolean ok) {
        if (!ok) throw new AssertionError("JDK-" + id);
        System.out.println("JDK-" + id + " PASS");
    }

    static GregorianCalendar calendar() {
        GregorianCalendar c = new GregorianCalendar(TimeZone.getTimeZone("UTC"), Locale.US);
        c.clear();
        return c;
    }

    static boolean roll(int month, int day, int amount, int expectedMonth, int expectedDay) {
        Calendar c = calendar();
        c.setFirstDayOfWeek(Calendar.SUNDAY);
        c.set(2020, month, day, 12, 34, 56);
        c.roll(Calendar.DAY_OF_WEEK, amount);
        return c.get(Calendar.YEAR) == 2020 && c.get(Calendar.MONTH) == expectedMonth
                && c.get(Calendar.DAY_OF_MONTH) == expectedDay && c.get(Calendar.HOUR_OF_DAY) == 12;
    }

    static GregorianCalendar week(int year, int number, int weekday) {
        GregorianCalendar c = calendar();
        c.setLenient(false);
        c.setFirstDayOfWeek(Calendar.MONDAY);
        c.setMinimalDaysInFirstWeek(4);
        c.set(Calendar.YEAR, year);
        c.set(Calendar.WEEK_OF_YEAR, number);
        if (weekday != 0) c.set(Calendar.DAY_OF_WEEK, weekday);
        return c;
    }

    static boolean strictWeeks() {
        GregorianCalendar first = week(2004, 1, 0);
        GregorianCalendar last = week(2020, 53, Calendar.SUNDAY);
        if (first.get(Calendar.WEEK_OF_YEAR) != 1 || first.getWeekYear() != 2004
                || first.get(Calendar.YEAR) != 2003 || first.get(Calendar.MONTH) != 11
                || first.get(Calendar.DAY_OF_MONTH) != 29 || last.getWeekYear() != 2020
                || last.get(Calendar.YEAR) != 2021 || last.get(Calendar.DAY_OF_MONTH) != 3) return false;
        try {
            week(2021, 53, Calendar.MONDAY).getTimeInMillis();
            return false;
        } catch (IllegalArgumentException expected) {
            return true;
        }
    }

    public static void main(String[] args) {
        check(8359859, roll(0, 4, 1, 0, 5) && roll(11, 27, -1, 11, 26)
                && roll(0, 4, 7, 0, 4) && roll(5, 6, 1, 4, 31));
        check(6609416, strictWeeks());
        DateTimeFormatter jp = DateTimeFormatter.ofPattern("GGGGG.yy.MM.dd", Locale.JAPAN)
                .withChronology(JapaneseChronology.INSTANCE);
        check(8065557, jp.parse("H.10.11.12", JapaneseDate::from).get(ChronoField.YEAR_OF_ERA) == 10
                && jp.parse("H.01.11.12", JapaneseDate::from).get(ChronoField.YEAR_OF_ERA) == 1
                && jp.parse("H.20.11.12", JapaneseDate::from).get(ChronoField.YEAR_OF_ERA) == 20
                && DateTimeFormatter.ofPattern("yy-MM-dd").parse("10-11-12").get(ChronoField.YEAR) == 2010);
    }
}
