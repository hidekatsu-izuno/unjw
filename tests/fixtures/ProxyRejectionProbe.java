import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Proxy;

public class ProxyRejectionProbe {
    public interface Example {}
    public interface MarkerA {}
    public interface MarkerB {}
    public interface MarkerC {}
    public interface MarkerD {}
    static final InvocationHandler HANDLER = (proxy, method, args) -> null;
    static void check(Class<?>... interfaces) {
        checkWith(ProxyRejectionProbe.class.getClassLoader(), interfaces);
    }
    @SuppressWarnings("deprecation")
    static void checkWith(ClassLoader loader, Class<?>... interfaces) {
        for (int i=0; i<2; i++) {
            try {
                if (i==0) Proxy.getProxyClass(loader, interfaces);
                else Proxy.newProxyInstance(loader, interfaces, HANDLER);
                throw new AssertionError("invalid proxy accepted");
            } catch (IllegalArgumentException ex) {
                String message = ex.getMessage();
                // Java 8 includes the process-specific loader identity.
                String prefix = "int is not visible from class loader: ";
                if (message != null && message.startsWith(prefix)
                        && message.endsWith(loader.toString())) {
                    message = prefix + "<application loader>";
                }
                System.out.println(message);
            }
        }
    }
    @SuppressWarnings("deprecation")
    public static void main(String[] args) {
        Class<?>[] tooMany = new Class<?>[65536];
        check(tooMany);
        java.util.Arrays.fill(tooMany, Runnable.class);
        check(tooMany);
        checkWith(null, Example.class);
        check(String.class);
        check(int.class);
        check(String[].class);
        check(Example.class, Example.class);
        check(Runnable.class, Example.class, Runnable.class);
        // A later duplicate must not mask an earlier non-interface, and vice versa.
        Class<?>[] many = {Runnable.class, Example.class, AutoCloseable.class,
                java.io.Serializable.class, Cloneable.class, Comparable.class,
                MarkerA.class, MarkerB.class, MarkerC.class, MarkerD.class,
                Example.class, String.class};
        Class<?>[] valid = java.util.Arrays.copyOf(many, 10);
        ClassLoader loader = Example.class.getClassLoader();
        Class<?> type = Proxy.getProxyClass(loader, valid);
        Object instance = Proxy.newProxyInstance(loader, valid.clone(), HANDLER);
        System.out.println(type == instance.getClass() && java.util.Arrays.equals(type.getInterfaces(), valid));
        check(many);
        many[9] = String.class;
        check(many);
        many[8] = Runnable.class;
        check(many);
    }
}
