import java.io.InputStream;
import java.util.ListResourceBundle;
import java.util.Locale;
import java.util.ResourceBundle;

public class DefinedClassBundleProbe extends ClassLoader {
    public static class Messages extends ListResourceBundle {
        @Override protected Object[][] getContents() {
            return new Object[][] {{"key", "from class"}};
        }
    }

    public static class Missing extends Messages {
        public Missing(int ignored) {}
    }

    public static class Broken extends Messages {
        public Broken() { throw new IllegalArgumentException("broken"); }
    }

    public static class Reader {
        public static ResourceBundle query(ClassLoader loader) {
            return ResourceBundle.getBundle("DefinedClassBundleProbe$Messages", Locale.ROOT, loader);
        }

        public static String read(ClassLoader loader) {
            return query(loader).getString("key");
        }
    }

    private Class<?> define(String name) throws Exception {
        try (InputStream in = getResourceAsStream(name + ".bin")) {
            byte[] bytes = in.readAllBytes();
            return defineClass("DefinedClassBundleProbe$" + name, bytes, 0, bytes.length);
        }
    }

    public static void main(String[] args) throws Exception {
        var loader = new DefinedClassBundleProbe();
        Class<?> messages = loader.define("Messages");
        Class<?> reader = loader.define("Reader");
        var query = reader.getMethod("query", ClassLoader.class);
        var read = reader.getMethod("read", ClassLoader.class);
        String name = messages.getName();
        var control = ResourceBundle.Control.getControl(ResourceBundle.Control.FORMAT_CLASS);
        var direct = control.newBundle(name, Locale.ROOT, "java.class", loader, false);
        System.out.println("direct " + (direct.getClass() == messages) + " " + direct.getString("key"));
        for (String simple : new String[] {"Missing", "Broken"}) {
            String candidate = loader.define(simple).getName();
            try {
                control.newBundle(candidate, Locale.ROOT, "java.class", loader, false);
                throw new AssertionError(candidate);
            } catch (Exception e) {
                System.out.println(simple + " " + e + " cause " + e.getCause());
            }
        }
        var main = ResourceBundle.getBundle(name, Locale.ROOT, loader);
        System.out.println("main " + (main.getClass() == messages) + " " + main.getString("key"));
        var other = (ResourceBundle)query.invoke(null, loader);
        System.out.println("same caller " + (query.invoke(null, loader) == other));
        System.out.println("distinct caller " + (main != other));
        System.out.println("reader " + read.invoke(null, loader));
        System.out.println("result " + other.getString("key"));
        ResourceBundle.clearCache(loader);
        System.out.println("cleared " + (query.invoke(null, loader) != other));
    }
}
