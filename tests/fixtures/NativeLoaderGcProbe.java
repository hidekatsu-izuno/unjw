import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.lang.ref.WeakReference;
import java.nio.file.Path;
import static java.lang.foreign.ValueLayout.JAVA_INT;

public class NativeLoaderGcProbe extends ClassLoader {
    public static class Use {
        public static MemorySegment load(String path) {
            SymbolLookup lookup = SymbolLookup.loaderLookup();
            System.load(path);
            return lookup.findOrThrow("lifecycle");
        }
    }

    private MemorySegment open(String path) throws Exception {
        try (InputStream in = getResourceAsStream("Use.bin")) {
            byte[] bytes = in.readAllBytes();
            Class<?> user = defineClass(null, bytes, 0, bytes.length);
            return (MemorySegment)user.getMethod("load", String.class).invoke(null, path);
        }
    }

    private static MemorySegment live;

    private static WeakReference<ClassLoader> bind(String path) throws Exception {
        NativeLoaderGcProbe loader = new NativeLoaderGcProbe();
        live = loader.open(path);
        return new WeakReference<>(loader);
    }

    private static void checkRetained(WeakReference<ClassLoader> ref, MethodHandle count)
            throws Throwable {
        System.gc();
        if (ref.get() == null || (int)count.invokeExact(0) != 10)
            throw new AssertionError("unloaded while symbol was reachable");
        System.out.println("retained " + live.scope().isAlive());
    }

    public static void main(String[] args) throws Throwable {
        try (Arena observer = Arena.ofConfined()) {
            MemorySegment counter = SymbolLookup.libraryLookup(Path.of(args[0]), observer)
                    .findOrThrow("lifecycle");
            MethodHandle count = Linker.nativeLinker().downcallHandle(counter,
                    FunctionDescriptor.of(JAVA_INT, JAVA_INT));
            WeakReference<ClassLoader> ref = bind(args[0]);
            checkRetained(ref, count);
            live = null;
            for (int attempt = 0; attempt < 60; attempt++) {
                System.gc();
                if (ref.get() == null && (int)count.invokeExact(0) == 11) break;
                Thread.sleep(20);
            }
            System.out.println("collected " + (ref.get() == null));
            System.out.println("hooks " + (int)count.invokeExact(0));
        }
    }
}
