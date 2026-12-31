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

    private static void invalid(Linker linker, FunctionDescriptor desc, Linker.Option... options) {
        try {
            linker.downcallHandle(desc, options);
            throw new AssertionError("accepted invalid options");
        } catch (IllegalArgumentException | NullPointerException e) {
            System.out.println(e.getClass().getSimpleName());
        }
    }

    private static void capture(Linker linker, Arena arena, SymbolLookup lib, MethodHandle read,
                                boolean guestChecks) throws Throwable {
        MemorySegment symbol = lib.findOrThrow("probe_errno");
        FunctionDescriptor desc = FunctionDescriptor.of(JAVA_INT, JAVA_INT);
        Linker.Option state = Linker.Option.captureCallState("errno");
        MethodHandle bound = linker.downcallHandle(symbol, desc, state);
        MemorySegment storage = arena.allocate(12, 4);
        storage.fill((byte)0);
        MemorySegment middle = storage.asSlice(4);
        System.out.println((int)bound.invokeExact(middle, 37));
        System.out.println(storage.get(JAVA_INT, 0) + "/" + storage.get(JAVA_INT, 4)
                + "/" + storage.get(JAVA_INT, 8));
        int[] data = {7, 8};
        MemorySegment heap = MemorySegment.ofArray(data);
        MethodHandle unbound = linker.downcallHandle(desc, Linker.Option.critical(true), state);
        System.out.println((int)unbound.invokeExact(symbol, heap, 21));
        System.out.println(data[0] + "/" + data[1]);
        invalid(linker, desc, state, state);
        remember(12345);
        for (MemorySegment bad : new MemorySegment[] {
                MemorySegment.NULL, null, storage.asSlice(1), storage.asSlice(0, 2), heap}) {
            try {
                int unused = (int)bound.invokeExact(bad, 99);
                throw new AssertionError(unused);
            } catch (IllegalArgumentException | NullPointerException | IndexOutOfBoundsException expected) {
                System.out.println(expected.getClass().getSimpleName());
            }
        }
        if (guestChecks) {
            // Deliberate unjw differences. Do not run the empty option on HotSpot.
            try {
                linker.downcallHandle(desc, Linker.Option.captureCallState());
                throw new AssertionError("empty capture");
            } catch (IllegalArgumentException expected) {}
            try {
                int unused = (int)bound.invokeExact(middle.asReadOnly(), 99);
                throw new AssertionError(unused);
            } catch (IllegalArgumentException expected) {}
            try {
                int unused = (int)unbound.invokeExact(symbol, heap.asReadOnly(), 99);
                throw new AssertionError(unused);
            } catch (IllegalArgumentException expected) {}
            if (storage.get(JAVA_INT, 4) != 37 || data[0] != 21)
                throw new AssertionError("read-only changed");
            MemorySegment expired;
            try (Arena temporary = Arena.ofConfined()) {
                expired = temporary.allocate(JAVA_INT);
            }
            try {
                int unused = (int)bound.invokeExact(expired, 99);
                throw new AssertionError(unused);
            } catch (IllegalStateException expected) {}
        }
        if ((long)read.invokeExact() != 12345L) throw new AssertionError("unexpected native effect");
        System.out.println((int)bound.invokeExact(middle, 0) + "/" + middle.get(JAVA_INT, 0));
    }

    private static MethodHandle counter(Linker linker, Path file, Arena arena) {
        MemorySegment symbol = SymbolLookup.libraryLookup(file, arena).findOrThrow("probe_tick");
        return linker.downcallHandle(symbol, FunctionDescriptor.of(JAVA_INT, JAVA_INT));
    }

    private static void lifetime(Linker linker, Path file) throws Throwable {
        try (Arena shared = Arena.ofShared()) {
            MethodHandle first = counter(linker, file, shared);
            try (Arena confined = Arena.ofConfined()) {
                MethodHandle second = counter(linker, file, confined);
                System.out.println("first " + (int)first.invokeExact(1));
                System.out.println("second " + (int)second.invokeExact(2));
            }
            System.out.println("retained " + (int)first.invokeExact(4));
        }
        try (Arena reopened = Arena.ofConfined()) {
            System.out.println("reopened " + (int)counter(linker, file, reopened).invokeExact(8));
        }
    }

    private static native boolean tables();

    public static void main(String[] args) throws Throwable {
        System.loadLibrary("unjwprobe");
        boolean guestChecks = args.length == 3 && args[2].equals("unjw-checks");
        if (guestChecks && !tables()) throw new AssertionError("JNI function tables");
        Linker linker = Linker.nativeLinker();
        lifetime(linker, Path.of(args[1] + ".arena"));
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
            for (boolean heap : new boolean[] {false, true}) {
                MethodHandle quick = linker.downcallHandle(add, integer, Linker.Option.critical(heap));
                System.out.println((int)quick.invokeExact(40, 2));
            }
            FunctionDescriptor variadic = FunctionDescriptor.of(JAVA_DOUBLE, JAVA_INT, JAVA_INT, JAVA_DOUBLE);
            MemorySegment sum = lib.findOrThrow("probe_variadic");
            Linker.Option tail = Linker.Option.firstVariadicArg(1);
            MethodHandle varBound = linker.downcallHandle(sum, variadic, tail);
            System.out.println((double)varBound.invokeExact(2, -5, 1.25));
            MethodHandle varFree = linker.downcallHandle(variadic, Linker.Option.critical(false), tail);
            System.out.println((double)varFree.invokeExact(sum, 2, 5, -0.5));
            MethodHandle empty = linker.downcallHandle(sum, FunctionDescriptor.of(JAVA_DOUBLE, JAVA_INT), tail);
            System.out.println((double)empty.invokeExact(0));
            invalid(linker, integer, tail, tail);
            invalid(linker, integer, Linker.Option.critical(false), Linker.Option.critical(true));
            invalid(linker, integer, Linker.Option.firstVariadicArg(-1));
            invalid(linker, integer, Linker.Option.firstVariadicArg(3));
            invalid(linker, integer, (Linker.Option)null);
            for (ValueLayout layout : new ValueLayout[]{JAVA_BOOLEAN, JAVA_BYTE, JAVA_SHORT, JAVA_CHAR, JAVA_FLOAT}) {
                invalid(linker, FunctionDescriptor.ofVoid(JAVA_INT, layout), tail);
            }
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
            capture(linker, arena, lib, read, guestChecks);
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
