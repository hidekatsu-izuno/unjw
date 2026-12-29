import java.text.Format;
import java.text.ParsePosition;
import java.time.*;
import java.time.chrono.IsoChronology;
import java.time.format.*;
import java.time.temporal.*;
import java.util.*;

public class TemporalBuilderExtensionsProbe {
    public static void main(String[] args) throws Exception {
        DateTimeFormatter ids = new DateTimeFormatterBuilder().parseCaseInsensitive()
                .appendChronologyId().toFormatter(Locale.US).withChronology(IsoChronology.INSTANCE);
        for (String name : new String[]{"Japanese", "thaibuddhist", "Minguo", "ISO"}) {
            ParsePosition position = new ParsePosition(0);
            TemporalAccessor raw = ids.parseUnresolved(name, position);
            System.out.println(position.getIndex() + "/" + raw.query(TemporalQueries.chronology())
                    + "/" + ids.parse(name).query(TemporalQueries.chronology()));
        }
        LocalDate day = LocalDate.of(2025, 3, 4);
        for (SignStyle style : SignStyle.values()) {
            for (int min : new int[]{1, 2}) {
                DateTimeFormatter lenient = new DateTimeFormatterBuilder().parseLenient()
                        .appendValue(ChronoField.DAY_OF_MONTH, min, 2, style).toFormatter(Locale.US);
                for (String input : new String[]{"+3", "-0", "-4", "123", "+x"}) {
                    ParsePosition pos = new ParsePosition(0);
                    TemporalAccessor value = lenient.parseUnresolved(input, pos);
                    System.out.println(pos + "/" + (value == null ? "invalid" : value.getLong(ChronoField.DAY_OF_MONTH)));
                }
            }
        }
        DateTimeFormatter adjacent = new DateTimeFormatterBuilder()
                .appendValue(ChronoField.MONTH_OF_YEAR, 1, 2, SignStyle.NORMAL)
                .appendValueReduced(ChronoField.YEAR, 2, 2, 2000).toFormatter(Locale.US);
        TemporalAccessor parsed = adjacent.parseUnresolved("123", new ParsePosition(0));
        System.out.println(parsed.getLong(ChronoField.MONTH_OF_YEAR) + "/" + parsed.getLong(ChronoField.YEAR));
        for (Locale locale : new Locale[]{Locale.JAPAN, Locale.US}) {
            DateTimeFormatter fmt = DateTimeFormatter.ofLocalizedDateTime(FormatStyle.FULL)
                    .withLocale(locale).withChronology(java.time.chrono.JapaneseChronology.INSTANCE);
            String text = fmt.format(day.atTime(15, 30).atZone(ZoneId.of("Asia/Tokyo")));
            System.out.println(text + "/" + ZonedDateTime.parse(text, fmt));
        }
        Locale british = Locale.forLanguageTag("en-US-u-rg-gbzzzz");
        System.out.println(ChronoField.AMPM_OF_DAY.getDisplayName(british));
        System.out.println(DateTimeFormatterBuilder.getLocalizedDateTimePattern(
                FormatStyle.FULL, FormatStyle.FULL, IsoChronology.INSTANCE, british));
        System.out.println(DateTimeFormatter.ofLocalizedDateTime(FormatStyle.SHORT)
                .withLocale(british).format(day.atTime(15, 30)));
        for (String pattern : new String[]{"F", "u yyyy", "Y YY YYY YYYY w W e", "n N A DD",
                "X XX XXX XXXX XXXXX Z x xx xxx xxxx xxxxx", "B BBBB BBBBB EEEE LLLL QQQQ",
                "''", "''''", "'o''clock'"}) {
            DateTimeFormatter display = DateTimeFormatter.ofPattern(pattern, Locale.US);
            System.out.println(display);
            if (pattern.equals("F")) System.out.println(display.format(day));
        }
        DateTimeFormatter offsetText = new DateTimeFormatterBuilder().parseCaseInsensitive()
                .appendOffset("+HH:MM", "UTC").toFormatter(Locale.US);
        for (String text : new String[]{"utc", "+1", "+:00", "+03:15"}) {
            ParsePosition pos = new ParsePosition(0);
            TemporalAccessor result = offsetText.parseUnresolved(text, pos);
            System.out.println(pos.getIndex() + "/" + pos.getErrorIndex() + "/"
                    + (result == null ? "missing" : result.getLong(ChronoField.OFFSET_SECONDS)));
        }
        for (boolean point : new boolean[]{false, true}) {
            DateTimeFormatter fraction = new DateTimeFormatterBuilder()
                    .appendFraction(ChronoField.NANO_OF_SECOND, 0, 3, point).toFormatter(Locale.US);
            System.out.println(fraction);
            for (int n : new int[]{0, 1, 100000, 120000000, 120000001}) {
                System.out.println("[" + fraction.format(LocalTime.ofNanoOfDay(n)) + "]");
            }
        }
        DateTimeFormatter pacific = DateTimeFormatter.ofPattern("HH:mm z / zzzz", Locale.US)
                .withZone(ZoneId.of("America/Los_Angeles"));
        for (int hour = 0; hour <= 2; hour++) {
            System.out.println(pacific.format(LocalDateTime.of(2015, 11, 1, hour, 30)));
        }
        for (String pattern : new String[]{"+HH", "+HMM", "+HH:MM:ss"}) {
            DateTimeFormatter offset = new DateTimeFormatterBuilder().parseLenient()
                    .appendOffset(pattern, "Z").toFormatter(Locale.US);
            for (String text : new String[]{"+01", "+010101", "+01:01:01", "+24"}) {
                try {
                    System.out.println(offset.parse(text).getLong(ChronoField.OFFSET_SECONDS));
                } catch (DateTimeParseException invalid) {
                    System.out.println("invalid offset");
                }
            }
        }
        DateTimeFormatter compactTime = new DateTimeFormatterBuilder().parseLenient()
                .appendValue(ChronoField.HOUR_OF_DAY, 2).appendValue(ChronoField.MINUTE_OF_HOUR, 2)
                .appendFraction(ChronoField.NANO_OF_SECOND, 3, 3, false).toFormatter(Locale.US);
        for (String text : new String[]{"1230", "123056", "1230567"}) {
            TemporalAccessor raw = compactTime.parseUnresolved(text, new ParsePosition(0));
            System.out.println(raw.getLong(ChronoField.HOUR_OF_DAY) + "/" + raw.getLong(ChronoField.MINUTE_OF_HOUR)
                    + "/" + (raw.isSupported(ChronoField.NANO_OF_SECOND) ? raw.getLong(ChronoField.NANO_OF_SECOND) : -1));
        }
        System.out.println(LocalDateTime.parse("20250304135704235", DateTimeFormatter.ofPattern("yyyyMMddHHmmssSSS")));
        DateTimeFormatter padded = new DateTimeFormatterBuilder().padNext(5).optionalStart()
                .appendValue(ChronoField.DAY_OF_MONTH).optionalEnd().toFormatter(Locale.US);
        System.out.println("[" + padded.format(day) + "][" + padded.format(YearMonth.from(day)) + "]");
        OffsetTime precise = OffsetTime.parse("12:34:56.000000123+05:30");
        for (String pattern : new String[]{"nnnnnn", "NN", "AA", "O", "OOOO"}) {
            DateTimeFormatter fmt = DateTimeFormatter.ofPattern(pattern, Locale.US);
            String text = fmt.format(precise);
            TemporalField field = switch (pattern.charAt(0)) {
                case 'n' -> ChronoField.NANO_OF_SECOND;
                case 'N' -> ChronoField.NANO_OF_DAY;
                case 'A' -> ChronoField.MILLI_OF_DAY;
                default -> ChronoField.OFFSET_SECONDS;
            };
            System.out.println(text + "/" + fmt.parse(text).getLong(field));
        }
        DateTimeFormatter optionalId = new DateTimeFormatterBuilder().optionalStart()
                .appendChronologyId().optionalEnd().toFormatter(Locale.US);
        for (TemporalAccessor value : new TemporalAccessor[]{day, DayOfWeek.MONDAY,
                LocalTime.NOON, OffsetTime.MIN, Instant.EPOCH}) {
            System.out.println(optionalId.format(value) + "/"
                    + optionalId.withChronology(IsoChronology.INSTANCE).format(value));
        }
        try {
            optionalId.withZone(ZoneOffset.UTC).format(OffsetTime.MIN);
            throw new AssertionError();
        } catch (DateTimeException expected) {
            System.out.println("conflicting offset");
        }
        try {
            optionalId.withChronology(java.time.chrono.ThaiBuddhistChronology.INSTANCE)
                    .format(YearMonth.of(2025, 3));
            throw new AssertionError();
        } catch (DateTimeException expected) {
            System.out.println("incomplete date");
        }
        DateTimeFormatter date = DateTimeFormatter.ofPattern("uuuu-MM-dd", Locale.US);
        DateTimeFormatter zoneId = new DateTimeFormatterBuilder().parseCaseInsensitive()
                .appendZoneId().toFormatter(Locale.US);
        for (String input : new String[]{"Europe/LondonXXX", "utc+02:30XXX", "GMT-03:WW",
                "Z0", "+01:30XXX", "GMT0", "UTCZ", "America/Bogusville"}) {
            ParsePosition pos = new ParsePosition(0);
            TemporalAccessor result = zoneId.parseUnresolved(input, pos);
            System.out.println(input + "/" + pos.getIndex() + "/" + pos.getErrorIndex()
                    + "/" + (result == null ? null : result.query(TemporalQueries.zoneId()))
                    + "/" + (result == null ? null : result.query(TemporalQueries.offset())));
        }
        System.out.println(date.parseUnresolved("2025-03-04", new ParsePosition(0))
                .query(TemporalQueries.chronology()));
        System.out.println(date.parse("2025-03-04").query(TemporalQueries.chronology()));
        System.out.println(date.toString());
        ParsePosition p = new ParsePosition(2);
        System.out.println(LocalDate.from(date.parse("--2025-03-04!", p)));
        System.out.println(p.getIndex());
        p = new ParsePosition(0);
        TemporalAccessor raw = date.parseUnresolved("2025-15-35", p);
        System.out.println(raw.getLong(ChronoField.MONTH_OF_YEAR));
        System.out.println(p.getIndex());
        p = new ParsePosition(0);
        System.out.println(date.parseUnresolved("bad", p) == null);
        System.out.println(p.getErrorIndex());
        System.out.println(date.parseBest("2025-03-04", LocalDateTime::from, LocalDate::from) instanceof LocalDate);
        Format format = date.toFormat(LocalDate::from);
        System.out.println(format.format(day));
        System.out.println(format.parseObject("2025-03-04"));
        for (String invalid : new String[]{"2025-X", "2025-03-04trailing"}) {
            try {
                format.parseObject(invalid);
                throw new AssertionError();
            } catch (java.text.ParseException ex) {
                System.out.println(ex.getErrorOffset() + "/" + ex.getMessage().contains(invalid));
            }
        }
        for (boolean positioned : new boolean[]{false, true}) {
            try {
                if (positioned) format.parseObject(null, new ParsePosition(0));
                else format.parseObject(null);
                throw new AssertionError();
            } catch (NullPointerException expected) {
                System.out.println("null text");
            }
        }
        System.out.println(date.toFormat().format(day));
        System.out.println(date.localizedBy(Locale.US).getLocale());
        System.out.println(date.getResolverFields() == null);
        DateTimeFormatter year = date.withResolverFields(ChronoField.YEAR);
        System.out.println(year.getResolverFields().size());
        System.out.println(year.parse("2025-03-04").isSupported(ChronoField.MONTH_OF_YEAR));
        System.out.println(date.withResolverFields(year.getResolverFields()).getResolverFields().contains(ChronoField.YEAR));

        DateTimeFormatter reduced = new DateTimeFormatterBuilder().appendValueReduced(ChronoField.YEAR, 2, 2, 1970)
            .appendLiteral('-').appendValue(ChronoField.MONTH_OF_YEAR, 2)
            .parseDefaulting(ChronoField.DAY_OF_MONTH, 1).toFormatter(Locale.US);
        System.out.println(reduced.format(day));
        System.out.println(LocalDate.parse("69-04", reduced));
        System.out.println(new DateTimeFormatterBuilder().appendValueReduced(ChronoField.YEAR, 2, 2, day)
            .appendLiteral('/').padNext(3, '_').appendValue(ChronoField.DAY_OF_MONTH).toFormatter().format(day));
        DateTimeFormatter flex = new DateTimeFormatterBuilder().parseLenient().appendValue(ChronoField.MONTH_OF_YEAR, 2)
            .appendLiteral('/').parseStrict().appendValue(ChronoField.DAY_OF_MONTH, 2).toFormatter();
        System.out.println(flex.parse("3/04").getLong(ChronoField.MONTH_OF_YEAR));
        ZonedDateTime value = day.atTime(12, 34).atZone(ZoneId.of("Asia/Tokyo"));
        DateTimeFormatter zones = new DateTimeFormatterBuilder()
            .appendZoneId().appendLiteral('|').appendZoneOrOffsetId().appendLiteral('|').appendZoneRegionId()
            .appendLiteral('|').appendOffset("+HH:MM", "zero").appendLiteral('|').appendLocalizedOffset(TextStyle.FULL)
            .appendLiteral('|').appendChronologyId().toFormatter(Locale.US);
        System.out.println(zones.format(value));
        DateTimeFormatter offsets = new DateTimeFormatterBuilder()
            .appendOffset("+HH", "hours-zero").appendLiteral('|')
            .appendOffset("+HH:MM", "minutes-zero").appendLiteral('|')
            .appendOffset("+HH:mm:ss", "zero").toFormatter(Locale.US);
        for (int seconds : new int[]{-59, 60, 3599, -3600}) {
            System.out.println(offsets.format(ZoneOffset.ofTotalSeconds(seconds)));
        }
        DateTimeFormatter compact = new DateTimeFormatterBuilder()
            .appendOffset("+HMMss", "Z").toFormatter(Locale.US);
        for (String offset : new String[]{"+530", "-1030", "+53045", "-103045"}) {
            System.out.println(compact.parse(offset).getLong(ChronoField.OFFSET_SECONDS));
        }
        Set<ZoneId> preferred = Collections.singleton(ZoneId.of("Asia/Shanghai"));
        DateTimeFormatter named = new DateTimeFormatterBuilder().appendZoneText(TextStyle.SHORT, preferred).toFormatter(Locale.US);
        System.out.println(named.parse("CST", ZoneId::from).getId());
        System.out.println(new DateTimeFormatterBuilder().appendGenericZoneText(TextStyle.FULL, preferred)
            .appendLiteral('|').appendDayPeriodText(TextStyle.FULL)
            .appendLiteral('|').appendChronologyText(TextStyle.FULL).toFormatter(Locale.US).format(value));
        System.out.println(ChronoField.AMPM_OF_DAY.getDisplayName(british));
        System.out.println(DateTimeFormatterBuilder.getLocalizedDateTimePattern("yMMMd", IsoChronology.INSTANCE, Locale.US));
        System.out.println(DateTimeFormatter.ofLocalizedPattern("yMMMd").withLocale(Locale.US).format(day));
        System.out.println(new DateTimeFormatterBuilder().appendLocalized("yMMMd").toFormatter(Locale.US).format(day));
        System.out.println(new DateTimeFormatterBuilder().appendLocalized(FormatStyle.SHORT, null).toFormatter(Locale.US).format(day));
    }
}
