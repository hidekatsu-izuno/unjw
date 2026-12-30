import java.awt.Canvas;
import java.awt.image.ImageObserver;

public class ComponentInitializationProbe {
    static class Observer extends Canvas {
        long delay = -1;

        @Override public void repaint(long ms, int x, int y, int width, int height) {
            delay = ms;
        }
    }

    public static void main(String[] args) {
        boolean invalid = args.length != 0;
        System.setProperty("awt.image.incrementaldraw", invalid ? "false" : "true");
        System.setProperty("awt.image.redrawrate", invalid ? "invalid" : "37");
        try {
            Observer first = new Observer();
            System.setProperty("awt.image.redrawrate", "5");
            first.imageUpdate(null, ImageObserver.SOMEBITS, 0, 0, 1, 1);
            System.out.println("first " + first.delay);
        } catch (ExceptionInInitializerError failure) {
            System.out.println("init " + failure.getCause().getClass().getName());
        }
        System.setProperty("awt.image.redrawrate", "9");
        try {
            Observer next = new Observer();
            next.imageUpdate(null, ImageObserver.SOMEBITS, 0, 0, 1, 1);
            System.out.println("next " + next.delay);
        } catch (NoClassDefFoundError failure) {
            System.out.println("erroneous");
        }
    }
}
