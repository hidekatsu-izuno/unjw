// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.PageAttributes;
import java.io.*;
import java.lang.Character.UnicodeBlock;
import java.lang.reflect.*;
import java.text.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class JdkStateBehaviorTest {
    private static class Pipe extends PipedInputStream {
        int capacity() {
            assertEquals(PIPE_SIZE, buffer.length);
            return PIPE_SIZE;
        }
    }

    @Test void defaultPipeWrapsToTheBeginningAfterTheReaderFreesSpace() throws IOException {
        try (var in = new Pipe(); var out = new PipedOutputStream(in)) {
            var payload = new byte[in.capacity()];
            Arrays.fill(payload, (byte) 3);
            out.write(payload);
            assertEquals(payload.length, in.available());
            assertEquals(3, in.read());
            out.write(42);
            assertEquals(payload.length, in.available());
            var expected = payload.clone();
            expected[expected.length - 1] = 42;
            assertArrayEquals(expected, in.readNBytes(payload.length));
            assertEquals(0, in.available());
        }
    }

    @Test @SuppressWarnings("deprecation")
    void surrogateCodeUnitsUseSpecificBlocksEvenThoughTheOldNameStillResolves() {
        assertSame(UnicodeBlock.SURROGATES_AREA, UnicodeBlock.forName("surrogates_area"));
        var pair = Character.toChars(0x1f600);
        assertSame(UnicodeBlock.HIGH_SURROGATES, UnicodeBlock.of(pair[0]));
        assertSame(UnicodeBlock.LOW_SURROGATES, UnicodeBlock.of(pair[1]));
        assertSame(UnicodeBlock.EMOTICONS, UnicodeBlock.of(Character.toCodePoint(pair[0], pair[1])));
        assertNotSame(UnicodeBlock.SURROGATES_AREA, UnicodeBlock.of(0xdb80));
    }

    @Test void pageUpdatesDoNotAlterTheClonedPrintJob() {
        var page = new PageAttributes();
        page.setPrintQuality(PageAttributes.PrintQualityType.HIGH);
        page.setOrientationRequested(PageAttributes.OrientationRequestedType.LANDSCAPE);
        var copy = (PageAttributes) page.clone();
        page.setPrintQuality(PageAttributes.PrintQualityType.NORMAL);
        page.setOrientationRequested(PageAttributes.OrientationRequestedType.PORTRAIT);
        assertSame(PageAttributes.PrintQualityType.HIGH, copy.getPrintQuality());
        assertSame(PageAttributes.OrientationRequestedType.LANDSCAPE, copy.getOrientationRequested());
        assertSame(PageAttributes.PrintQualityType.NORMAL, page.getPrintQuality());
        assertSame(PageAttributes.OrientationRequestedType.PORTRAIT, page.getOrientationRequested());
        assertNotEquals(page, copy);
    }

    private static class Callback extends Proxy implements Runnable {
        Callback(InvocationHandler handler) { super(handler); }
        public void run() {
            try {
                h.invoke(this, Runnable.class.getMethod("run"), null);
            } catch (Throwable failure) {
                throw new UndeclaredThrowableException(failure);
            }
        }
    }

    @Test void aHandwrittenProxyDispatchesThroughItsHandlerButIsNotAGeneratedClass() {
        var calls = new ArrayList<Object>();
        InvocationHandler handler = (proxy, method, args) -> {
            assertEquals("run", method.getName());
            calls.add(proxy);
            return null;
        };
        var manual = new Callback(handler);
        var automatic = (Runnable) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[]{Runnable.class}, handler);
        manual.run();
        automatic.run();
        assertSame(manual, calls.getFirst());
        assertSame(automatic, calls.getLast());
        assertThrows(IllegalArgumentException.class, () -> Proxy.getInvocationHandler(manual));
        assertSame(handler, Proxy.getInvocationHandler(automatic));
    }

    private static final class LocalDay extends DateFormat {
        LocalDay() {
            super();
            calendar = new GregorianCalendar(TimeZone.getTimeZone("UTC"), Locale.ROOT);
            numberFormat = NumberFormat.getIntegerInstance(Locale.ROOT);
        }
        private DateFormat formatter() {
            var formatter = new SimpleDateFormat("yyyy-MM-dd", Locale.ROOT);
            formatter.setCalendar(calendar);
            return formatter;
        }
        public StringBuffer format(Date date, StringBuffer target, FieldPosition field) {
            return formatter().format(date, target, field);
        }
        public Date parse(String text, ParsePosition pos) { return formatter().parse(text, pos); }
    }

    @Test void clonedDateFormatsKeepIndependentTimeZonesAndLeniency() throws Exception {
        DateFormat utc = new LocalDay();
        var west = (DateFormat) utc.clone();
        west.setTimeZone(TimeZone.getTimeZone("GMT-08:00"));
        west.setLenient(false);
        assertEquals("1970-01-01", utc.format(new Date(0)));
        assertEquals("1969-12-31", west.format(new Date(0)));
        assertEquals(8 * 3600_000L, west.parse("1970-01-01").getTime());
        assertThrows(ParseException.class, () -> west.parse("2025-02-29"));
        assertEquals("2025-03-01", utc.format(utc.parse("2025-02-29")));
    }
}
