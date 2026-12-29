import java.awt.Canvas;
import java.awt.Graphics2D;
import java.awt.GraphicsConfiguration;
import java.awt.image.BufferedImage;
import java.awt.Panel;
import java.awt.image.ImageObserver;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.lang.reflect.Method;

public final class DefinedAwtStateProbe extends ClassLoader {
    public static final class Reader extends Canvas {
        long delay = -1;
        public void repaint(long ms, int x, int y, int w, int h) { delay = ms; }
        public static Object[] graphics(int type) {
            Graphics2D g = new BufferedImage(2, 3, type).createGraphics();
            try {
                GraphicsConfiguration gc = g.getDeviceConfiguration();
                return new Object[] {gc, gc.getDevice(), gc.getImageCapabilities(),
                        gc.getBufferCapabilities()};
            } finally {
                g.dispose();
            }
        }
        public static String read() {
            Reader observer = new Reader();
            observer.imageUpdate(null, ImageObserver.SOMEBITS, 0, 0, 1, 1);
            return observer.getName() + "/" + new Panel().getName() + "/" + observer.delay;
        }
    }

    static final class Local extends Canvas {
        long delay = -1;
        public void repaint(long ms, int x, int y, int w, int h) { delay = ms; }
    }

    private Method reader() throws Exception {
        try (InputStream in = getResourceAsStream("Reader.bin")) {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] buffer = new byte[4096];
            for (int n; (n = in.read(buffer)) != -1;) out.write(buffer, 0, n);
            byte[] bytes = out.toByteArray();
            return defineClass("DefinedAwtStateProbe$Reader", bytes, 0, bytes.length).getMethod("read");
        }
    }

    private static void compareGraphics(Method first, Method second) throws Exception {
        Method a = first.getDeclaringClass().getMethod("graphics", int.class);
        Method b = second.getDeclaringClass().getMethod("graphics", int.class);
        GraphicsConfiguration previous = null;
        for (int type = 1; type <= BufferedImage.TYPE_BYTE_INDEXED; type++) {
            Object[] one = (Object[]) a.invoke(null, type);
            Object[] two = (Object[]) b.invoke(null, type);
            Graphics2D g = new BufferedImage(4, 1, type).createGraphics();
            try {
                GraphicsConfiguration gc = g.getDeviceConfiguration();
                System.out.println(type + "/" + (gc == previous) + "/" + (gc == one[0])
                        + "/" + (gc == two[0]) + "/" + (gc.getDevice() == one[1])
                        + "/" + (gc.getDevice() == two[1])
                        + "/" + (gc.getImageCapabilities() == one[2])
                        + "/" + (gc.getImageCapabilities() == two[2])
                        + "/" + (gc.getBufferCapabilities() == one[3])
                        + "/" + (gc.getBufferCapabilities() == two[3])
                        + "/" + (gc.getBufferCapabilities().getFrontBufferCapabilities() == one[2])
                        + "/" + (gc.getBufferCapabilities().getBackBufferCapabilities() == two[2]));
                previous = gc;
            } finally {
                g.dispose();
            }
        }
    }

    public static void main(String[] args) throws Exception {
        boolean disabled = args.length > 0 && args[0].equals("off");
        System.setProperty("awt.image.incrementaldraw", Boolean.toString(!disabled));
        System.setProperty("awt.image.redrawrate", disabled || args.length == 0 ? "37" : args[0]);
        Local local = new Local();
        local.imageUpdate(null, ImageObserver.SOMEBITS, 0, 0, 1, 1);
        System.out.println(local.getName() + "/" + local.getName() + "/" + local.delay);
        System.setProperty("awt.image.incrementaldraw", Boolean.toString(disabled));
        System.setProperty("awt.image.redrawrate", "5");
        Method first = new DefinedAwtStateProbe().reader();
        System.out.println(first.invoke(null));
        Panel named = new Panel();
        named.setName("chosen");
        System.out.println(named.getName() + "/" + new Panel().getName());
        Method second = new DefinedAwtStateProbe().reader();
        System.out.println(second.invoke(null));
        System.out.println(first.invoke(null));
        System.out.println(new Canvas().getName() + "/" + new Panel().getName());
        if (args.length == 0) compareGraphics(first, second);
    }
}
