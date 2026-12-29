import java.time.*;
import java.util.*;
import java.util.stream.Stream;

public class DatesUntilProbe {
    static void show(Stream<LocalDate> dates) {
        System.out.println(Arrays.toString(dates.toArray()));
    }

    static void invalid(LocalDate start, LocalDate end, Period step) {
        try {
            start.datesUntil(end, step);
            throw new AssertionError();
        } catch (NullPointerException e) {
            System.out.println(e.getClass().getName());
        } catch (IllegalArgumentException | ArithmeticException e) {
            System.out.println(e);
        }
    }

    public static void main(String[] args) {
        LocalDate start = LocalDate.of(2024, 1, 31);
        LocalDate end = LocalDate.of(2024, 7, 31);
        System.out.println(start.datesUntil(end, Period.ofMonths(1))
                .allMatch(date -> !date.isBefore(start) && date.isBefore(end)));
        System.out.println(start.datesUntil(end, Period.ofMonths(1))
                .collect(java.util.stream.Collectors.toList()));
        show(start.datesUntil(start.plusDays(4)));
        show(start.datesUntil(end, Period.ofMonths(1)));
        show(end.datesUntil(start, Period.ofMonths(-1)));
        show(start.datesUntil(end, Period.of(0, 1, 2)));
        show(end.datesUntil(start, Period.of(0, -1, -2)));
        show(end.datesUntil(start, Period.ofDays(-40)));
        show(start.datesUntil(end, Period.of(1, -11, 0)));
        show(start.datesUntil(start, Period.ofDays(-1)));
        show(LocalDate.MAX.datesUntil(LocalDate.MAX.minusDays(4), Period.ofDays(-2)));
        show(LocalDate.MIN.datesUntil(LocalDate.MIN.plusDays(5), Period.ofDays(2)));
        show(LocalDate.MIN.datesUntil(LocalDate.MAX).limit(3));
        System.out.println(LocalDate.MIN.datesUntil(LocalDate.MAX).count());
        System.out.println(LocalDate.MAX.datesUntil(LocalDate.MIN, Period.ofMonths(-1)).count());
        System.out.println(start.datesUntil(end, Period.ofYears(Integer.MAX_VALUE)).count());
        System.out.println(start.datesUntil(end, Period.ofMonths(1)).skip(2).findFirst().get());
        for (Stream<LocalDate> s : Arrays.asList(start.datesUntil(start), start.datesUntil(end),
                start.datesUntil(end, Period.ofMonths(1)))) {
            Spliterator<LocalDate> it = s.spliterator();
            System.out.println(it.characteristics() + " " + it.getExactSizeIfKnown());
        }
        try { end.datesUntil(start); }
        catch (IllegalArgumentException e) { System.out.println(e); }
        invalid(start, end, Period.ZERO);
        invalid(start, end, Period.ofMonths(-1));
        invalid(end, start, Period.ofMonths(1));
        invalid(start, start, Period.of(0, 1, -1));
        invalid(start, end, Period.of(0, -1, 1));
        invalid(end, start, Period.of(1, -12, 0));
        invalid(start, end, Period.of(1, -12, 0));
        invalid(start, null, Period.ZERO);
        invalid(start, null, Period.ofDays(1));
        invalid(start, end, null);
    }
}
