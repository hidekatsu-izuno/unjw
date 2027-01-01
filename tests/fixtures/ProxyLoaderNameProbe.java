import java.lang.reflect.Proxy;

@SuppressWarnings("deprecation")
public class ProxyLoaderNameProbe {
    static final class Loader extends ClassLoader {
        int names;
        boolean ready;
        int displays;
        Loader() { super(null); ready = true; }
        // Compiled against Java 8. Overrides ClassLoader.getName starting with Java 9.
        public String getName() { names++; return ready ? "late" : "initial"; }
        public String toString() { displays++; return "custom"; }
    }

    public interface Hidden {}
    public static void main(String[] args) {
        Loader loader = new Loader();
        System.out.println("initial=" + loader.names);
        String id = " @" + Integer.toHexString(System.identityHashCode(loader));
        for (Class<?> type : new Class<?>[] { Hidden.class, int.class, String[].class }) {
            for (int i = 0; i < 2; i++) {
                try {
                    if (i == 0) Proxy.getProxyClass(loader, type);
                    else Proxy.newProxyInstance(loader, new Class<?>[]{type}, (p,m,a) -> null);
                    throw new AssertionError("invalid proxy");
                } catch (IllegalArgumentException ex) {
                    System.out.println(ex.getMessage().replace(id, " @<id>"));
                }
            }
        }
        System.out.println("getName=" + loader.names + " toString=" + loader.displays);
    }
}
