package proxy.owner;

import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Method;
import java.lang.reflect.Proxy;

public final class DefaultModuleProbe {
    public static void main(String[] args) throws Throwable {
        for (String name : new String[]{"HiddenDefault", "PrivateDefault"}) {
            Class<?> api = Class.forName("proxy.peer.closed." + name);
            Object proxy = Proxy.newProxyInstance(api.getClassLoader(), new Class<?>[]{api},
                    (p, m, a) -> { throw new AssertionError(); });
            Method method = api.getMethod("value");
            try {
                System.out.println(InvocationHandler.invokeDefault(proxy, method));
            } catch (IllegalAccessException error) {
                System.out.println(error.getMessage());
            }
        }
    }
}
