import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Method;
import defaults.fixture.DefaultAccess;

public final class ProxyDefaultAccessProbe {
    public static void main(String[] args) throws Throwable {
        Object receiver = DefaultAccess.proxy();
        Method method = DefaultAccess.method();
        System.out.println("same package " + DefaultAccess.call(receiver, method));
        check(receiver, method);
        method.setAccessible(true);
        check(receiver, method);
    }

    private static void check(Object receiver, Method method) throws Throwable {
        try {
            InvocationHandler.invokeDefault(receiver, method);
            throw new AssertionError("default method unexpectedly accessible");
        } catch (IllegalAccessException expected) {
            System.out.println("access rejected " + expected.getMessage());
        }
    }
}
