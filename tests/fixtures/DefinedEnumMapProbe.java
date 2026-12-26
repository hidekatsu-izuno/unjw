import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.lang.invoke.MethodHandles;
import java.nio.charset.CoderResult;
import java.nio.file.FileSystems;
import java.time.ZoneOffset;
import java.time.Clock;
import java.time.DayOfWeek;
import java.time.Period;
import java.time.Duration;
import java.time.temporal.WeekFields;
import java.util.ResourceBundle.Control;
import java.util.Spliterators;
import java.time.temporal.TemporalQueries;
import java.util.Base64;
import java.util.EnumMap;
import java.util.OptionalInt;
import java.util.OptionalLong;
import java.util.OptionalDouble;
import java.util.concurrent.TimeUnit;

public final class DefinedEnumMapProbe extends ClassLoader {
    public static final EnumMap<TimeUnit, Object> MAP = new EnumMap<>(TimeUnit.class);

    public static final Object[] ORIGINAL = {
        FileSystems.getDefault(), FileSystems.getDefault().provider(),
        TemporalQueries.zoneId(), TemporalQueries.precision(), ZoneOffset.ofHours(2),
        Base64.getEncoder(), Base64.getDecoder(), Base64.getUrlEncoder(), Base64.getMimeDecoder(),
        OptionalInt.empty(), OptionalLong.empty(), OptionalDouble.empty(),
        System.getenv(), MethodHandles.publicLookup(),
        CoderResult.malformedForLength(2), CoderResult.unmappableForLength(2),
        Clock.systemUTC(), WeekFields.of(DayOfWeek.TUESDAY, 5),
        Period.ZERO.getUnits(), Duration.ZERO.getUnits(),
        Spliterators.emptySpliterator(), Spliterators.emptyIntSpliterator(),
        Spliterators.emptyLongSpliterator(), Spliterators.emptyDoubleSpliterator(),
        Control.getControl(Control.FORMAT_DEFAULT), Control.getControl(Control.FORMAT_CLASS),
        Control.getNoFallbackControl(Control.FORMAT_CLASS),
        Control.getNoFallbackControl(Control.FORMAT_PROPERTIES)
    };

    public static final class Reader {
        public static void visit() {
            System.out.println("incoming " + MAP.containsKey(TimeUnit.SECONDS)
                    + " " + (MAP.get(TimeUnit.SECONDS) == null)
                    + " " + (MAP.put(TimeUnit.SECONDS, "changed") == null));
            MAP.put(TimeUnit.MINUTES, null);
            Object[] local = {
                FileSystems.getDefault(), FileSystems.getDefault().provider(),
                TemporalQueries.zoneId(), TemporalQueries.precision(), ZoneOffset.ofHours(2),
                Base64.getEncoder(), Base64.getDecoder(), Base64.getUrlEncoder(), Base64.getMimeDecoder(),
                OptionalInt.empty(), OptionalLong.empty(), OptionalDouble.empty(),
                System.getenv(), MethodHandles.publicLookup(),
                CoderResult.malformedForLength(2), CoderResult.unmappableForLength(2),
                Clock.systemUTC(), WeekFields.of(DayOfWeek.TUESDAY, 5),
                Period.ZERO.getUnits(), Duration.ZERO.getUnits(),
                Spliterators.emptySpliterator(), Spliterators.emptyIntSpliterator(),
                Spliterators.emptyLongSpliterator(), Spliterators.emptyDoubleSpliterator(),
                Control.getControl(Control.FORMAT_DEFAULT), Control.getControl(Control.FORMAT_CLASS),
                Control.getNoFallbackControl(Control.FORMAT_CLASS),
                Control.getNoFallbackControl(Control.FORMAT_PROPERTIES)
            };
            for (int i = 0; i < local.length; ++i)
                System.out.println("identity " + i + " " + (local[i] == ORIGINAL[i]));
        }
    }

    private Class<?> reader() throws Exception {
        try (InputStream in = getResourceAsStream("Reader.bin")) {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] chunk = new byte[4096];
            int n;
            while ((n = in.read(chunk)) != -1) out.write(chunk, 0, n);
            byte[] data = out.toByteArray();
            return defineClass("DefinedEnumMapProbe$Reader", data, 0, data.length);
        }
    }

    public static void main(String[] args) throws Exception {
        MAP.put(TimeUnit.SECONDS, null);
        new DefinedEnumMapProbe().reader().getMethod("visit").invoke(null);
        System.out.println("outgoing " + MAP.get(TimeUnit.SECONDS)
                + " " + MAP.containsKey(TimeUnit.MINUTES)
                + " " + (MAP.get(TimeUnit.MINUTES) == null)
                + " " + (MAP.remove(TimeUnit.MINUTES) == null));
    }
}
