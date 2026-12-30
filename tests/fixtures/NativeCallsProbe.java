import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Path;
import static java.lang.foreign.ValueLayout.*;

public class NativeCallsProbe {
    private static native int add_values(int x, int y);
    private native long combine(long x, int y);
    private static native int overloaded(int x);
    private static native double overloaded(double x);
    private static native boolean references();
    private static native void remember(long value);
    private static native int missing();

    public static void main(String[] args) throws Throwable {
        System.loadLibrary("unjwprobe");
        Linker linker = Linker.nativeLinker();
        FunctionDescriptor integer = FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT);
        System.out.println(add_values(18, 24));
        System.out.println(new NativeCallsProbe().combine(4294967296L, -17));
        System.out.println(overloaded(11));
        System.out.println(overloaded(12.5));
        System.out.println(references());
        try {
            missing();
            throw new AssertionError("missing method linked");
        } catch (UnsatisfiedLinkError expected) {
            System.out.println("unresolved");
        }
        MethodHandle bound;
        try (Arena arena = Arena.ofConfined()) {
            SymbolLookup lib = SymbolLookup.libraryLookup(Path.of(args[1]), arena);
            System.out.println(lib.find("no_such_unjw_symbol").isEmpty());
            MemorySegment add = lib.findOrThrow("probe_add");
            bound = linker.downcallHandle(add, integer);
            System.out.println((int) bound.invokeExact(-2, 37));
            MethodHandle unbound = linker.downcallHandle(integer);
            System.out.println((int) unbound.invokeExact(add, 31, 9));
            MethodHandle mixed = linker.downcallHandle(SymbolLookup.loaderLookup().findOrThrow("probe_mixed"),
                FunctionDescriptor.of(JAVA_DOUBLE, JAVA_LONG, JAVA_FLOAT, JAVA_DOUBLE));
            System.out.println((double) mixed.invokeExact(21L, 2.5f, -0.25));
            MethodHandle narrow = linker.downcallHandle(lib.findOrThrow("probe_narrow"),
                FunctionDescriptor.of(JAVA_SHORT, JAVA_BOOLEAN, JAVA_BYTE, JAVA_CHAR));
            System.out.println((short) narrow.invokeExact(true, (byte)-8, 'A'));
            MethodHandle store = linker.downcallHandle(lib.findOrThrow("probe_set"), FunctionDescriptor.ofVoid(JAVA_LONG));
            MethodHandle read = linker.downcallHandle(lib.findOrThrow("probe_get"), FunctionDescriptor.of(JAVA_LONG));
            remember(-4294967297L);
            System.out.println((long) read.invokeExact());
            store.invokeExact(4294967300L);
            System.out.println((long) read.invokeExact());
            MethodHandle absolute = linker.downcallHandle(linker.defaultLookup().findOrThrow("abs"),
                FunctionDescriptor.of(JAVA_INT, JAVA_INT));
            System.out.println((int) absolute.invokeExact(-123));
        }
        try {
            int value = (int) bound.invokeExact(1, 2);
            throw new AssertionError(value);
        } catch (IllegalStateException expected) {
            System.out.println("closed");
        }
    }
}
