import java.lang.reflect.Proxy;

// This probe also runs on Java 8, before the module visibility checks.
public final class ProxyReturnConflictsProbe {
    public interface IntValue { int test(); }
    public interface LongValue { long test(); }
    public interface VoidValue { void test(); }
    public interface NumberValue { Number select(String[] names, int index); }
    public interface TextValue { CharSequence select(String[] names, int index); }
    public interface Rows { Object[][] rows(int[][] matrix); }
    public interface Counts { int[] rows(int[][] matrix); }

    @SuppressWarnings("deprecation")
    private static void reject(Class<?>... interfaces) {
        ClassLoader loader = ProxyReturnConflictsProbe.class.getClassLoader();
        for (int i = 0; i < 2; i++) {
            try {
                if (i == 0) Proxy.getProxyClass(loader, interfaces);
                else Proxy.newProxyInstance(loader, interfaces, (proxy, method, args) -> null);
                throw new AssertionError("accepted incompatible return types");
            } catch (IllegalArgumentException expected) {
                System.out.println(expected.getMessage());
            }
        }
    }

    public static void main(String[] args) {
        reject(IntValue.class, LongValue.class, NumberValue.class, TextValue.class);
        reject(NumberValue.class, TextValue.class, IntValue.class, LongValue.class);
        reject(TextValue.class, LongValue.class, NumberValue.class, IntValue.class);
        reject(VoidValue.class, LongValue.class);
        reject(Rows.class, Counts.class);
        // remove(Object) returns boolean in Collection and Object in Map.
        reject(java.util.Collection.class, java.util.Map.class);
        reject(java.util.Map.class, java.util.Collection.class);
    }
}
