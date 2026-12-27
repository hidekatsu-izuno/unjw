import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpCookie;
import java.net.URI;
import java.nio.channels.Channels;
import java.nio.channels.FileChannel;
import java.nio.file.Paths;
import java.nio.file.StandardOpenOption;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.ZoneOffset;
import java.util.Calendar;
import java.util.Collections;
import java.util.GregorianCalendar;
import java.util.IllformedLocaleException;
import java.util.LinkedList;
import java.util.Locale;
import java.util.TimeZone;
import java.util.regex.Pattern;
import java.util.zip.Inflater;
import java.util.zip.InflaterOutputStream;

public class CoreLibraryBugsProbe {
    static int failures;

    static void check(int issue, boolean ok) {
        if (!ok) ++failures;
        System.out.println("JDK-" + issue + (ok ? " PASS" : " FAIL"));
    }

    static HttpCookie cookie(String attributes) {
        return HttpCookie.parse("Set-Cookie: id=x; " + attributes).get(0);
    }

    static void network() {
        URI a = URI.create("http://h/");
        URI b = URI.create("http://h:2147483647/");
        check(8393499, a.compareTo(b) < 0 && b.compareTo(a) > 0);
        String past = "Expires=Sat, 01 Jan 2000 00:00:00 GMT";
        check(8351983, cookie(past + "; Max-Age=77").getMaxAge() == 77
                && cookie("Max-Age=77; " + past).getMaxAge() == 77
                && cookie("Expires=bad; Max-Age=0").hasExpired());
        HttpCookie session = cookie("Expires=not-a-date");
        check(8380549, session.getMaxAge() == -1 && !session.hasExpired()
                && cookie(past).hasExpired());
    }

    static void channels() throws Exception {
        try (FileChannel file = FileChannel.open(Paths.get("data"), StandardOpenOption.READ)) {
            InputStream in = Channels.newInputStream(file);
            file.position(10);
            check(8392974, in.available() == 0);
            boolean ok = in.skip(1) == 0 && file.position() == 10;
            file.position(1);
            check(8394316, ok && in.skip(Long.MAX_VALUE) == 2 && file.position() == 3);
        }
    }

    static boolean rejects(Locale locale) {
        try {
            new Locale.Builder().setLocale(locale);
            return false;
        } catch (IllformedLocaleException expected) {
            return true;
        }
    }

    static void locales() {
        boolean rejected = false;
        try {
            new Locale.LanguageRange("en", Double.NaN);
        } catch (IllegalArgumentException expected) {
            rejected = true;
        }
        check(8387261, rejected && new Locale.LanguageRange("en", 0).getWeight() == 0);
        Locale.Builder builder = new Locale.Builder().setLanguage("de");
        rejected = false;
        try {
            builder.setLanguageTag("abcd-abc-US");
        } catch (IllformedLocaleException expected) {
            rejected = expected.getErrorIndex() == 5;
        }
        check(8387253, rejected && builder.build().getLanguage().equals("de")
                && Locale.forLanguageTag("abcdefgh-abc-US").toLanguageTag().equals("abcdefgh")
                && Locale.forLanguageTag("zh-cmn-Hans").toLanguageTag().equals("cmn-Hans"));
        check(8387455, rejects(new Locale("ja", "JP", "JP").stripExtensions())
                && rejects(Locale.forLanguageTag("th-TH-u-nu-latn-x-lvariant-TH"))
                && !rejects(new Locale("ja", "JP", "JP")));
        boolean keys;
        try {
            Locale parsed = Locale.forLanguageTag("en-9-nine-a-abc-x-1-private");
            Locale copy = new Locale.Builder().setLocale(parsed).setExtension('0', "two").build();
            keys = copy.toLanguageTag().equals("en-0-two-9-nine-a-abc-x-1-private")
                    && "nine".equals(copy.getExtension('9')) && copy.getExtension('1') == null
                    && copy.getExtensionKeys().size() == 4 && copy.getExtensionKeys().contains('0');
        } catch (IllformedLocaleException expected) {
            keys = false;
        }
        check(8387185, keys);
    }

    static void time() {
        Calendar c = new GregorianCalendar(TimeZone.getTimeZone("GMT"));
        c.clear();
        c.set(2005, 8, 12, 15, 30, 45);
        long start = c.getTimeInMillis();
        c.roll(Calendar.HOUR, 24);
        boolean same = c.getTimeInMillis() == start;
        c.setTimeInMillis(start);
        c.roll(Calendar.HOUR_OF_DAY, -24);
        check(8367901, same && c.getTimeInMillis() == start);
        Clock fixed = Clock.fixed(Instant.ofEpochMilli(-123), ZoneOffset.UTC);
        try {
            check(8310232, Clock.tick(fixed, Duration.ofNanos(1000)).millis() == -123);
        } catch (ArithmeticException failure) {
            check(8310232, false);
        }
    }

    static void rotate() {
        LinkedList<Integer> list = new LinkedList<>();
        for (int i = 0; i < 100; ++i) list.add(i);
        Collections.rotate(list, Integer.MIN_VALUE);
        check(8394544, list.get(0) == 48 && list.get(99) == 47);
    }

    static void graphemes() {
        String single = "👍\uFE0F\u200D👍\u200D👍";
        String pair = "👍\u200D\u200D👍";
        check(8393247, Pattern.matches("\\X", single)
                && Pattern.matches("\\X\\b{g}\\X", pair)
                && !Pattern.matches("\\X", pair));
    }

    static void inflater() throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        boolean rejected = false;
        try (InflaterOutputStream out = new InflaterOutputStream(bytes)) {
            out.finish();
            try {
                out.write(1);
            } catch (IOException expected) {
                rejected = true;
            } catch (RuntimeException wrongException) {
                // Older implementations access the ended inflater.
            }
        }
        Inflater supplied = new Inflater();
        try (InflaterOutputStream out = new InflaterOutputStream(bytes, supplied)) {
            out.finish();
            // Complete the empty zlib member after testing a single-byte write.
            out.write(0x78);
            out.write(new byte[]{(byte) 0x9c, 3, 0, 0, 0, 0, 1});
        } finally {
            supplied.end();
        }
        check(8369181, rejected);
    }

    public static void main(String[] args) throws Exception {
        network();
        channels();
        locales();
        time();
        rotate();
        if (args.length == 0 || Integer.parseInt(args[0]) >= 17) graphemes();
        inflater();
        if (failures != 0) throw new AssertionError(failures);
    }
}
