import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.DateTimeParseException;
import java.time.format.ResolverStyle;
import java.time.temporal.ChronoField;
import java.time.temporal.TemporalAccessor;
import java.time.temporal.TemporalQueries;

import static java.time.temporal.ChronoField.*;

public class TemporalTimeResolverProbe {
    private static void resolve(ChronoField field, long value, ChronoField other, long extra) {
        DateTimeFormatterBuilder builder = new DateTimeFormatterBuilder().appendValue(field);
        String input = Long.toString(value);
        if (other != null) {
            builder.appendLiteral(' ').appendValue(other);
            input += " " + extra;
        }
        for (ResolverStyle style : ResolverStyle.values()) {
            DateTimeFormatter formatter = builder.toFormatter().withResolverStyle(style);
            try {
                TemporalAccessor result = formatter.parse(input);
                System.out.println(style + "/" + field + "/" + result.getLong(field) + "/"
                        + result.query(TemporalQueries.localTime()) + "/"
                        + result.query(DateTimeFormatter.parsedExcessDays()));
            } catch (DateTimeParseException ex) {
                System.out.println(style + "/" + field + "/invalid");
            }
        }
    }

    public static void main(String[] args) {
        for (ChronoField field : new ChronoField[]{AMPM_OF_DAY, MINUTE_OF_DAY, SECOND_OF_DAY,
                MILLI_OF_DAY, MICRO_OF_DAY, NANO_OF_DAY}) {
            resolve(field, -1, null, 0);
            resolve(field, field.range().getMaximum() + 1, null, 0);
        }
        resolve(MINUTE_OF_DAY, 650, AMPM_OF_DAY, 0);
        resolve(MINUTE_OF_DAY, 650, AMPM_OF_DAY, 1);
        resolve(MILLI_OF_DAY, 4250002, MICRO_OF_SECOND, 2004);
        resolve(MILLI_OF_DAY, 4250002, NANO_OF_SECOND, 2000004);
        resolve(MICRO_OF_DAY, 4250000002L, NANO_OF_SECOND, 2004);
        resolve(MICRO_OF_DAY, 4250000002L, NANO_OF_SECOND, 3004);
        resolve(MILLI_OF_DAY, 4250002, MILLI_OF_SECOND, 3);
    }
}
