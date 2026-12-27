import java.net.HttpCookie;

public class OpenJdkCookieExpiryProbe {
    private static long age(String expires) {
        return HttpCookie.parse("a=b; Expires=" + expires + "; Path=/").get(0).getMaxAge();
    }

    private static void checkDate(String date) {
        long before = System.currentTimeMillis() / 1000;
        long actual = age(date);
        long after = System.currentTimeMillis() / 1000;
        // 2040-01-01T12:30:45Z. Max-Age truncates fractional seconds.
        long expected = 2209033845L;
        if (actual < expected - after - 1 || actual > expected - before)
            throw new AssertionError("JDK-8242628 " + date + " age=" + actual);
    }

    public static void main(String[] args) {
        checkDate("Sun, 01-Jan-2040 12:30:45 UTC");
        checkDate("Sun, 01 Jan 2040 12:30:45 utc");
        checkDate("Sun, 01 Jan 2040 12:30:45 GMT");
        checkDate("Sun, 01 Jan 2040 12:30:45 PST");
        checkDate("Sun, 01 Jan 2040 12:30:45");
        checkDate("Sun Jan 01 2040 12:30:45 UTC");
        if (age("Sat, 11-Jul-2020 19:19:08 UTC") != 0)
            throw new AssertionError("JDK-8242628 past UTC date");
        if (age("Sun, 01 Jan 2040 25:30:45 UTC") != -1)
            throw new AssertionError("invalid time");
        if (HttpCookie.parse("a=b; Expires=Sat, 11-Jul-2020 19:19:08 UTC; Max-Age=77")
                .get(0).getMaxAge() != 77)
            throw new AssertionError("Max-Age precedence");
    }
}
