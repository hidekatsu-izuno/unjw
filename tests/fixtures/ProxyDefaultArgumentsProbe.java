import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Method;
import java.lang.reflect.Proxy;

public class ProxyDefaultArgumentsProbe {
    private static int calls;

    public interface Sample {
        default double sum(int n, double d, String... labels) {
            calls++;
            return n + d + (labels == null ? 0 : labels.length);
        }
    }

    private static void check(Object proxy, Method method, Object... args) throws Throwable {
        try {
            System.out.println(InvocationHandler.invokeDefault(proxy, method, args));
        } catch (IllegalArgumentException failure) {
            Throwable cause = failure.getCause();
            System.out.println(failure.getMessage());
            if (cause != null) {
                System.out.println(cause.getClass().getName() + " / " + cause.getMessage());
            }
        }
    }

    public static void main(String[] args) throws Throwable {
        Object proxy = Proxy.newProxyInstance(Sample.class.getClassLoader(),
                new Class<?>[] {Sample.class}, (p, m, a) -> null);
        Method method = Sample.class.getMethod("sum", int.class, double.class, String[].class);
        check(proxy, method, 'A', 2L, new String[] {"a", "b"});
        check(proxy, method, (short) 2, 0.5f, null);
        check(proxy, method, 1, 2, new Object[] {"x"});
        check(proxy, method, 1, 2, new int[1]);
        check(proxy, method, 1, 2, "x", "y");
        check(proxy, method, null, 2, new String[0]);
        check(proxy, method, 1L, 2, new String[0]);
        // OpenJDK groups conversions by type in a HashMap. No particular
        // failing argument is guaranteed to be reported first.
        try {
            InvocationHandler.invokeDefault(proxy, method, null, false, 3);
            throw new AssertionError("invalid arguments accepted");
        } catch (IllegalArgumentException failure) {
            Throwable cause = failure.getCause();
            System.out.println(cause instanceof NullPointerException || cause instanceof ClassCastException);
        }
        check(proxy, method, 1, false, new String[0]);
        check(proxy, method, 1, null, new String[0]);
        check(proxy, method, (Object[]) null);
        System.out.println("calls=" + calls);
    }
}
