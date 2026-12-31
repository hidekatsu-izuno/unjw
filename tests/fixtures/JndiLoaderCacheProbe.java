import java.util.Hashtable;
import javax.naming.Context;
import javax.naming.spi.InitialContextFactory;
import javax.naming.spi.NamingManager;

public class JndiLoaderCacheProbe {
    public static class Factory implements InitialContextFactory {
        static int made;
        final int id = ++made;
        public Context getInitialContext(Hashtable<?,?> env) {
            System.out.println(env.get("step") + " " + id);
            return null;
        }
    }
    public static class Other extends Factory {}

    public static void main(String[] args) throws Exception {
        Thread t = Thread.currentThread();
        ClassLoader original = t.getContextClassLoader();
        ClassLoader child = new ClassLoader(original) {};
        Hashtable<String,Object> env = new Hashtable<>();
        try {
            int step = 0;
            for (ClassLoader loader : new ClassLoader[] {original, child, child, original, null, child}) {
                t.setContextClassLoader(loader);
                env.put("step", ++step);
                for (Class<?> type : new Class<?>[] {Factory.class, Other.class, Factory.class}) {
                    env.put(Context.INITIAL_CONTEXT_FACTORY, type.getName());
                    NamingManager.getInitialContext(env);
                }
            }
        } finally {
            t.setContextClassLoader(original);
        }
    }
}
