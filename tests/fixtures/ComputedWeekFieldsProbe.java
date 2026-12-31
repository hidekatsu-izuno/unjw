import java.time.DayOfWeek;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.temporal.IsoFields;
import java.time.temporal.TemporalField;
import java.time.temporal.TemporalUnit;
import java.time.temporal.WeekFields;
import java.util.Locale;

public final class ComputedWeekFieldsProbe {
    public static void main(String[] args) {
        LocalDate oldYear = LocalDate.of(2015, 12, 31);
        LocalDate newYear = oldYear.plusDays(1);
        for (WeekFields week : new WeekFields[] {
                WeekFields.ISO, WeekFields.SUNDAY_START, WeekFields.of(DayOfWeek.SATURDAY, 7)
        }) {
            System.out.println(week + ":" + (week.dayOfWeek() == week.dayOfWeek()));
            for (TemporalField field : new TemporalField[] {
                    week.dayOfWeek(), week.weekOfMonth(), week.weekOfYear(),
                    week.weekOfWeekBasedYear(), week.weekBasedYear()
            }) {
                System.out.println(field.getDisplayName(Locale.US) + ":" + field.getDisplayName(Locale.GERMAN)
                        + ":" + field.getDisplayName(Locale.JAPAN) + ":" + field.getDisplayName(Locale.ROOT));
                System.out.println(field + ":" + field.range() + ":" + field.getBaseUnit()
                        + ":" + field.getRangeUnit() + ":" + field.isDateBased() + ":" + field.isTimeBased());
                System.out.println(oldYear.get(field) + ":" + newYear.getLong(field) + ":"
                        + oldYear.range(field) + ":" + newYear.range(field) + ":"
                        + newYear.atTime(LocalTime.NOON).get(field) + ":" + LocalTime.NOON.isSupported(field));
            }
            System.out.println(newYear.with(week.dayOfWeek(), 1) + ":"
                    + newYear.with(week.weekOfMonth(), 2) + ":"
                    + newYear.with(week.weekOfYear(), 2) + ":"
                    + oldYear.with(week.weekBasedYear(), 2017));
        }
        TemporalUnit weekYears = WeekFields.WEEK_BASED_YEARS;
        TemporalUnit quarters = IsoFields.QUARTER_YEARS;
        LocalDate distant = LocalDate.of(2021, 1, 1);
        LocalDateTime dateTime = oldYear.atTime(LocalTime.NOON);
        System.out.println((weekYears == IsoFields.WEEK_BASED_YEARS) + ":"
                + weekYears.getDuration() + ":" + weekYears.isDurationEstimated() + ":"
                + weekYears.isSupportedBy(oldYear) + ":" + weekYears.isSupportedBy(LocalTime.NOON));
        System.out.println(weekYears.addTo(oldYear, 1) + ":" + weekYears.addTo(dateTime, -1)
                + ":" + oldYear.until(distant, weekYears));
        System.out.println(quarters.addTo(oldYear, 7) + ":" + quarters.addTo(oldYear, -7)
                + ":" + quarters.between(oldYear, distant) + ":" + quarters.getDuration());
    }
}
