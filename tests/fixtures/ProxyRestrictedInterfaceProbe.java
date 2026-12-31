import java.io.InputStream;
import java.lang.invoke.MethodHandles;
import java.lang.reflect.Proxy;

@SuppressWarnings("deprecation")
public class ProxyRestrictedInterfaceProbe {
    public sealed interface Restricted permits Open {}
    public non-sealed interface Open extends Restricted {}

    static void reject(Class<?> hidden, Class<?>... types) {
        ClassLoader loader = ProxyRestrictedInterfaceProbe.class.getClassLoader();
        for (int i = 0; i < 2; i++) {
            try {
                if (i == 0) Proxy.getProxyClass(loader, types);
                else Proxy.newProxyInstance(loader, types, (p, m, a) -> null);
                throw new AssertionError("restricted interface accepted");
            } catch (IllegalArgumentException expected) {
                String message = expected.getMessage();
                // The hidden name includes a VM-specific suffix.
                if (message.startsWith(hidden.getName() + " ")) {
                    message = "<hidden>" + message.substring(hidden.getName().length());
                }
                System.out.println(message);
            }
        }
    }

    public static void main(String[] args) throws Exception {
        Class<?> hidden;
        try (InputStream in = ProxyRestrictedInterfaceProbe.class.getResourceAsStream("/hidden.bin")) {
            hidden = MethodHandles.lookup().defineHiddenClass(in.readAllBytes(), false).lookupClass();
        }
        reject(hidden, Restricted.class);
        reject(hidden, hidden);
        reject(hidden, Open.class, Restricted.class);
        reject(hidden, Restricted.class, hidden);
        reject(hidden, hidden, Restricted.class);
        reject(hidden, Open.class, Open.class, hidden);
        Object open = Proxy.newProxyInstance(Open.class.getClassLoader(), new Class<?>[]{Open.class},
                (p, m, a) -> null);
        System.out.println(open instanceof Restricted);
    }
}

interface HiddenProxyInterface {}
