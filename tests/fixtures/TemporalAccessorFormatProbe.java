import java.time.*;
import java.time.format.DateTimeFormatter;
import java.time.temporal.*;

public class TemporalAccessorFormatProbe implements TemporalAccessor {
    final ZonedDateTime value = ZonedDateTime.parse("2024-12-31T15:07:03.120+01:00[Europe/Paris]");
    boolean partial;
    long offset = 3600;

    public boolean isSupported(TemporalField field) {
        if (partial && (field == ChronoField.SECOND_OF_MINUTE || field == ChronoField.NANO_OF_SECOND
                || field == ChronoField.OFFSET_SECONDS)) return false;
        return value.isSupported(field);
    }

    public long getLong(TemporalField field) {
        if (!isSupported(field)) throw new UnsupportedTemporalTypeException(field.toString());
        if (field == ChronoField.OFFSET_SECONDS) return offset;
        return value.getLong(field);
    }

    @SuppressWarnings("unchecked")
    public <R> R query(TemporalQuery<R> query) {
        if (query == TemporalQueries.zoneId()) return (R) value.getZone();
        return TemporalAccessor.super.query(query);
    }

    public static void main(String[] args) {
        TemporalAccessorFormatProbe accessor = new TemporalAccessorFormatProbe();
        for (DateTimeFormatter format : new DateTimeFormatter[]{
                DateTimeFormatter.ISO_LOCAL_DATE_TIME, DateTimeFormatter.ISO_OFFSET_TIME,
                DateTimeFormatter.ISO_ZONED_DATE_TIME, DateTimeFormatter.ISO_INSTANT,
                DateTimeFormatter.RFC_1123_DATE_TIME, DateTimeFormatter.ISO_ORDINAL_DATE,
                DateTimeFormatter.BASIC_ISO_DATE, DateTimeFormatter.ISO_WEEK_DATE,
                DateTimeFormatter.ofPattern("uuuu/MM/dd HH:mm:ss.SSS XXX")}) {
            System.out.println(format.format(accessor));
        }
        TemporalAccessor instant = DateTimeFormatter.ISO_INSTANT.parseUnresolved(
                "2001-01-01T00:00:00.1Z", new java.text.ParsePosition(0));
        System.out.println(instant.getLong(ChronoField.INSTANT_SECONDS));
        TemporalAccessor week = DateTimeFormatter.ISO_WEEK_DATE.parseUnresolved(
                "+123456-W04-5", new java.text.ParsePosition(0));
        System.out.println(week.getLong(IsoFields.WEEK_BASED_YEAR) + "/"
                + week.getLong(IsoFields.WEEK_OF_WEEK_BASED_YEAR) + "/" + week.getLong(ChronoField.DAY_OF_WEEK));
        DateTimeFormatter mjd = DateTimeFormatter.ofPattern("g");
        for (String day : new String[]{"-1", "0", "40587"}) {
            LocalDate parsed = LocalDate.parse(day, mjd);
            System.out.println(parsed + "/" + mjd.format(parsed));
        }
        for (long offset : new long[]{59, -59, 60, 360000, -363660, Integer.MIN_VALUE,
                Integer.MAX_VALUE, Long.MIN_VALUE, Long.MAX_VALUE, 3600}) {
            accessor.offset = offset;
            try {
                System.out.println(DateTimeFormatter.RFC_1123_DATE_TIME.format(accessor));
            } catch (ArithmeticException ex) {
                System.out.println(ex);
            }
        }
        for (int offset : new int[]{-59, 0, 59, 60}) {
            System.out.println(DateTimeFormatter.RFC_1123_DATE_TIME.format(
                    accessor.value.withZoneSameLocal(ZoneOffset.ofTotalSeconds(offset))));
        }
        accessor.partial = true;
        System.out.println(DateTimeFormatter.ISO_DATE_TIME.format(accessor));
        System.out.println(DateTimeFormatter.ISO_TIME.format(accessor));
        System.out.println(DateTimeFormatter.ISO_DATE.format(accessor));
    }
}
