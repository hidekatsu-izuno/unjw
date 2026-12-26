import java.lang.invoke.MethodHandles;
import java.lang.reflect.*;
import java.util.Arrays;

public class ProxyPrivateMembersProbe {
    interface Contract { int apply(int value); }
    public static void main(String[] args) throws Exception {
        Object proxy = Proxy.newProxyInstance(Contract.class.getClassLoader(),
                new Class<?>[] {Contract.class}, (p, method, argv) -> {
                    System.out.println("handler " + method.getName());
                    return 7;
                });
        Class<?> type = proxy.getClass();
        try {
            Method method = type.getDeclaredMethod("proxyClassLookup", MethodHandles.Lookup.class);
            System.out.println(method.getName() + " " + Modifier.toString(method.getModifiers())
                    + " " + method.getReturnType().getName() + " " + Arrays.toString(method.getExceptionTypes()));
            method.setAccessible(true);
            for (MethodHandles.Lookup lookup : new MethodHandles.Lookup[] {
                    MethodHandles.lookup(), MethodHandles.publicLookup(), null}) {
                try {
                    method.invoke(null, lookup);
                    throw new AssertionError("unexpected proxy lookup");
                } catch (InvocationTargetException ex) {
                    Throwable cause = ex.getCause();
                    System.out.println(cause.getClass().getName() + " " + cause.getMessage());
                }
            }
        } catch (NoSuchMethodException ex) {
            System.out.println("absent");
        }
        System.out.println(((Contract) proxy).apply(3));
    }
}
