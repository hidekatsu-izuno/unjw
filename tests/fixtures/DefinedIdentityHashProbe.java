import java.io.InputStream;
import java.lang.invoke.MethodHandles;

public final class DefinedIdentityHashProbe {
    public static final class Body {
        public static void assign(Object[] values, int[] hashes) {
            for (int i = 1; i < values.length; i += 2) {
                hashes[i] = System.identityHashCode(values[i]);
            }
            for (int i = 0; i < values.length; i++) {
                if (hashes[i] != System.identityHashCode(values[i]))
                    throw new AssertionError("changed in hidden class");
            }
        }
    }

    public static void main(String[] args) throws Exception {
        Class<?> body;
        try (InputStream data = DefinedIdentityHashProbe.class.getResourceAsStream("/hash-body.bin")) {
            body = MethodHandles.lookup().defineHiddenClass(data.readAllBytes(), false).lookupClass();
        }
        Object[] values = new Object[512];
        int[] hashes = new int[values.length];
        for (int i = 0; i < values.length; i++) {
            values[i] = new Object();
            if ((i & 1) == 0) hashes[i] = System.identityHashCode(values[i]);
        }
        body.getMethod("assign", Object[].class, int[].class).invoke(null, values, hashes);
        int overlap = 0;
        for (int i = 0; i < values.length; i++) {
            if (hashes[i] != System.identityHashCode(values[i]) || hashes[i] != values[i].hashCode())
                throw new AssertionError("changed in application");
            if ((i & 1) == 0) continue;
            for (int j = 0; j < values.length; j += 2) {
                if (hashes[i] == hashes[j]) {
                    overlap++;
                    break;
                }
            }
        }
        // Individual collisions are legal. Detect replay of a counter range.
        System.err.println("cross-image hash overlap: " + overlap);
        if (overlap > values.length / 8) throw new AssertionError("overlap=" + overlap);
        System.out.println("stable across images without systematic collisions");
    }
}
