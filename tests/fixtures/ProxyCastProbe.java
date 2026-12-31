import java.lang.reflect.Proxy;

public final class ProxyCastProbe {
    public interface Target {}
    public interface Source {
        Target reference();
        Target[][] matrix();
        Runnable task();
        Object[] array();
        String text();
        int number();
    }

    private static ClassLoader named;

    private static void check(Runnable call) {
        try {
            call.run();
            throw new AssertionError("invalid return accepted");
        } catch (ClassCastException expected) {
            String message = expected.getMessage();
            if (named != null) {
                // Only normalize the identity of this exact loader.
                String id = " @" + Integer.toHexString(System.identityHashCode(named));
                message = message.replace(id, " @<id>");
            }
            System.out.println(message);
        }
    }

    public static void main(String[] args) {
        exercise(null);
    }

    static void exercise(ClassLoader loader) {
        named = loader;
        Object[] result = {null};
        Source proxy = (Source) Proxy.newProxyInstance(loader == null ? Source.class.getClassLoader() : loader,
                new Class<?>[]{Source.class}, (self, method, arguments) -> result[0]);
        for (Object value : new Object[]{new ProxyCastProbe(), new int[]{}, proxy}) {
            result[0] = value;
            check(() -> proxy.reference());
            check(() -> proxy.matrix());
            check(() -> proxy.task());
            check(() -> proxy.array());
            check(() -> proxy.text());
            check(() -> proxy.number());
        }
    }
}
