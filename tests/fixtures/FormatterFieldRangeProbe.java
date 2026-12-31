import java.time.temporal.*;
import java.util.*;

public class FormatterFieldRangeProbe implements TemporalAccessor {
    long period;
    public boolean isSupported(TemporalField f) { return true; }
    public long getLong(TemporalField f) {
        if (f == ChronoField.AMPM_OF_DAY) return period;
        if (f == ChronoField.CLOCK_HOUR_OF_AMPM) return 5;
        return 0;
    }
    static void show(String pattern, Object arg) {
        try {
            System.out.println(String.format(Locale.US, pattern, arg));
        } catch (RuntimeException ex) {
            System.out.println(ex.getClass().getName());
        }
    }
    static class Custom extends FormatterFieldRangeProbe {
        public boolean isSupported(TemporalField f) { return false; }
        public int get(TemporalField f) {
            if (f == ChronoField.NANO_OF_SECOND) throw new UnsupportedTemporalTypeException("nano");
            if (f == ChronoField.MILLI_OF_SECOND) return 321;
            if (f == ChronoField.MINUTE_OF_HOUR) throw new IllegalStateException("minute");
            if (f == ChronoField.SECOND_OF_MINUTE) throw new java.time.DateTimeException("second");
            return 1;
        }
        public long getLong(TemporalField f) {
            if (f == ChronoField.INSTANT_SECONDS) return 42;
            if (f == ChronoField.MILLI_OF_SECOND) return 765;
            throw new AssertionError(f);
        }
    }

    public static void main(String[] args) {
        FormatterFieldRangeProbe value = new FormatterFieldRangeProbe();
        for (long n : new long[]{Long.MAX_VALUE, Long.MIN_VALUE, 1L << 62, -1, 2, 0, 1}) {
            value.period = n;
            show("%tp", value);
            show("%tr", value);
        }
        show("%tN", java.time.LocalTime.of(1, 2, 3, 123456789));
        show("%tN", java.time.Instant.ofEpochSecond(1, 987654321));
        Custom custom = new Custom();
        for (String pattern : new String[]{"%tp", "%tN", "%tL", "%ts", "%tQ", "%tM", "%tS", "%tp"}) {
            show(pattern, custom);
        }
    }
}
