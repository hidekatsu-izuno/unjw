import java.io.InputStream;
import java.lang.ref.Cleaner;
import java.lang.ref.Reference;
import java.time.InstantSource;
import java.time.OffsetDateTime;
import java.time.chrono.ChronoLocalDate;
import java.time.chrono.ChronoLocalDateTime;
import java.time.chrono.ChronoZonedDateTime;
import java.util.HashSet;
import javax.imageio.metadata.IIOMetadataFormatImpl;
import org.w3c.dom.bootstrap.DOMImplementationRegistry;

public final class DefinedRuntimeServicesProbe extends ClassLoader {
    public static final class Reader {
        public static Object[] values() throws Exception {
            return new Object[] {
                InstantSource.system(), OffsetDateTime.timeLineOrder(),
                ChronoLocalDate.timeLineOrder(), ChronoLocalDateTime.timeLineOrder(),
                ChronoZonedDateTime.timeLineOrder(),
                IIOMetadataFormatImpl.getStandardFormatInstance(),
                DOMImplementationRegistry.newInstance().getDOMImplementation("LS"),
                Cleaner.create(), System.lineSeparator()
            };
        }
    }

    private Class<?> reader() throws Exception {
        try (InputStream input = getResourceAsStream("Reader.bin")) {
            byte[] bytes = input.readAllBytes();
            return defineClass("DefinedRuntimeServicesProbe$Reader", bytes, 0, bytes.length);
        }
    }

    public static void main(String[] args) throws Exception {
        Object[] original = {
            InstantSource.system(), OffsetDateTime.timeLineOrder(),
            ChronoLocalDate.timeLineOrder(), ChronoLocalDateTime.timeLineOrder(),
            ChronoZonedDateTime.timeLineOrder(),
            IIOMetadataFormatImpl.getStandardFormatInstance(),
            DOMImplementationRegistry.newInstance().getDOMImplementation("LS"),
            Cleaner.create(), System.lineSeparator()
        };
        Class<?> type = new DefinedRuntimeServicesProbe().reader();
        Object[] local = (Object[])type.getMethod("values").invoke(null);
        for (int i = 0; i < original.length; i++) {
            if (original[i] == null || local[i] == null) throw new AssertionError(i);
            System.out.println("same " + i + " " + (original[i] == local[i]));
        }
        HashSet<String> workers = new HashSet<>();
        boolean unique = true;
        for (Thread worker : Thread.getAllStackTraces().keySet()) {
            String name = worker.getName();
            if (name.startsWith("Cleaner-")) unique &= workers.add(name);
        }
        System.out.println("distinct cleaners " + (unique && workers.size() >= 2));
        Reference.reachabilityFence(original);
        Reference.reachabilityFence(local);
    }
}
