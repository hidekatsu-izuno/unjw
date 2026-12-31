import java.io.InputStream;
import java.util.Locale;
import java.util.ResourceBundle;
import java.util.ResourceBundle.Control;
import java.util.spi.ResourceBundleControlProvider;

public final class DefinedBundleControlProbe extends ClassLoader {
    public static final class Provider implements ResourceBundleControlProvider {
        private int calls;

        public Control getControl(String base) {
            if (!base.equals("ProbeMessages")) return null;
            System.out.println("control=" + ++calls);
            return Control.getControl(Control.FORMAT_PROPERTIES);
        }
    }

    public static final class Reader {
        public static String read() {
            return ResourceBundle.getBundle("ProbeMessages", Locale.ROOT,
                ClassLoader.getSystemClassLoader()).getString("message");
        }
    }

    private Object read() throws Exception {
        try (InputStream in = getResourceAsStream("Reader.bin")) {
            byte[] bytes = in.readAllBytes();
            return defineClass("DefinedBundleControlProbe$Reader", bytes, 0, bytes.length)
                .getMethod("read").invoke(null);
        }
    }

    public static void main(String[] args) throws Exception {
        System.out.println(new DefinedBundleControlProbe().read());
        ResourceBundle.clearCache();
        System.out.println(ResourceBundle.getBundle("ProbeMessages", Locale.ROOT).getString("message"));
        System.out.println(new DefinedBundleControlProbe().read());
        System.out.println(ResourceBundle.getBundle("ProbeMessages", Locale.ROOT,
            Control.getControl(Control.FORMAT_PROPERTIES)).getString("message"));
    }
}
