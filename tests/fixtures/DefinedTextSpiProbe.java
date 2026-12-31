import java.io.InputStream;
import java.text.NumberFormat;
import java.util.Locale;

public final class DefinedTextSpiProbe extends ClassLoader {
    public static final class Reader {
        public static int warmup() { return 1; }
        public static String read() {
            return NumberFormat.getCurrencyInstance(Locale.US).format(8L);
        }
    }

    private Class<?> define() throws Exception {
        try (InputStream in = getResourceAsStream("Reader.bin")) {
            byte[] bytes = in.readAllBytes();
            return defineClass("DefinedTextSpiProbe$Reader", bytes, 0, bytes.length);
        }
    }

    private static void measure() throws Exception {
        long start = System.nanoTime();
        Class<?> reader = new DefinedTextSpiProbe().define();
        long defined = System.nanoTime();
        var warmup = reader.getMethod("warmup");
        var read = reader.getMethod("read");
        long lookedUp = System.nanoTime();
        System.out.println(warmup.invoke(null));
        long ready = System.nanoTime();
        System.out.println(read.invoke(null));
        long first = System.nanoTime();
        System.out.println(read.invoke(null));
        long second = System.nanoTime();
        System.out.println(new DefinedTextSpiProbe().define().getMethod("read").invoke(null));
        long last = System.nanoTime();
        System.err.println("ns define=" + (defined - start) + " lookup=" + (lookedUp - defined)
            + " warmup=" + (ready - lookedUp) + " first=" + (first - ready)
            + " repeat=" + (second - first) + " secondLoader=" + (last - second));
    }

    public static void main(String[] args) throws Exception {
        System.setProperty("java.locale.providers", "SPI,CLDR");
        if (args.length > 0 && "measure".equals(args[0])) {
            measure();
            return;
        }
        var read = new DefinedTextSpiProbe().define().getMethod("read");
        if (args.length > 0) System.out.println(read.invoke(null));
        System.out.println(NumberFormat.getNumberInstance(Locale.US).format(7L));
        System.out.println(read.invoke(null));
        System.out.println(new DefinedTextSpiProbe().define().getMethod("read").invoke(null));
        System.out.println(NumberFormat.getIntegerInstance(Locale.US).format(9L));
        System.out.println("created=" + TextSpiStateProbe.Numbers.created);
    }
}
