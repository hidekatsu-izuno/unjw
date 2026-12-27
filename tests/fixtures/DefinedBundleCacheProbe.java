import java.io.InputStream;
import java.util.Locale;
import java.util.ResourceBundle;

public final class DefinedBundleCacheProbe extends ClassLoader {
    public static final class Reader {
        public static ResourceBundle query(ClassLoader loader) {
            return ResourceBundle.getBundle("ProbeMessages", Locale.ROOT, loader);
        }
        public static void clear(ClassLoader loader) {
            if (loader == null) ResourceBundle.clearCache();
            else ResourceBundle.clearCache(loader);
        }
    }

    public static final class Peer {
        public static ResourceBundle query(ClassLoader loader) {
            return ResourceBundle.getBundle("ProbeMessages", Locale.ROOT, loader);
        }
    }

    private Class<?> define(String name) throws Exception {
        try (InputStream in = getResourceAsStream(name + ".bin")) {
            byte[] bytes = in.readAllBytes();
            return defineClass("DefinedBundleCacheProbe$" + name, bytes, 0, bytes.length);
        }
    }

    private static ResourceBundle query(ClassLoader loader) {
        return ResourceBundle.getBundle("ProbeMessages", Locale.ROOT, loader);
    }

    public static void main(String[] args) throws Exception {
        ClassLoader app = DefinedBundleCacheProbe.class.getClassLoader();
        var first = new DefinedBundleCacheProbe();
        Class<?> reader = first.define("Reader");
        var peer = first.define("Peer").getMethod("query", ClassLoader.class);
        var separate = new DefinedBundleCacheProbe().define("Reader").getMethod("query", ClassLoader.class);
        var read = reader.getMethod("query", ClassLoader.class);
        var clear = reader.getMethod("clear", ClassLoader.class);
        var main = query(app);
        var other = (ResourceBundle)read.invoke(null, app);
        System.out.println(main.getString("message") + "/" + other.getString("message"));
        System.out.println("same caller " + (other == read.invoke(null, app)));
        System.out.println("different caller " + (main == other));
        System.out.println("same module " + (other == peer.invoke(null, app)));
        var isolated = separate.invoke(null, app);
        System.out.println("distinct module " + (isolated != other));
        clear.invoke(null, new Object[]{null});
        System.out.println("separate retained " + (isolated == separate.invoke(null, app)));
        System.out.println("own cleared " + (other != read.invoke(null, app)));
        System.out.println("app retained " + (main == query(app)));
        clear.invoke(null, app);
        System.out.println("app cleared " + (main != query(app)));
        other = (ResourceBundle)read.invoke(null, app);
        ResourceBundle.clearCache(app);
        System.out.println("reader cleared " + (other != read.invoke(null, app)));
    }
}
