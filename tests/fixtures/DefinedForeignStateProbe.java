import java.io.InputStream;
import java.lang.foreign.*;

public class DefinedForeignStateProbe extends ClassLoader {
    public static class Reader {
        public static Object[] values() {
            return new Object[] {
                Linker.nativeLinker(), Linker.nativeLinker().canonicalLayouts(),
                Linker.Option.critical(true), Linker.Option.critical(false),
                Linker.Option.captureStateLayout(), ValueLayout.JAVA_INT,
                ValueLayout.JAVA_INT.varHandle(), ValueLayout.JAVA_LONG_UNALIGNED.varHandle(),
                Arena.global(), MemorySegment.NULL
            };
        }
    }

    public static void main(String[] args) throws Exception {
        Object[] local = {
            Linker.nativeLinker(), Linker.nativeLinker().canonicalLayouts(),
            Linker.Option.critical(true), Linker.Option.critical(false),
            Linker.Option.captureStateLayout(), ValueLayout.JAVA_INT,
            ValueLayout.JAVA_INT.varHandle(), ValueLayout.JAVA_LONG_UNALIGNED.varHandle(),
            Arena.global(), MemorySegment.NULL
        };
        try (InputStream input = DefinedForeignStateProbe.class.getResourceAsStream("Reader.bin")) {
            byte[] bytes = input.readAllBytes();
            Class<?> reader = new DefinedForeignStateProbe().defineClass(null, bytes, 0, bytes.length);
            Object[] other = (Object[])reader.getMethod("values").invoke(null);
            for (int i = 0; i < local.length; i++) {
                System.out.println(i + " " + (local[i] == other[i]));
            }
            System.out.println(other[2] != other[3]);
        }
    }
}
