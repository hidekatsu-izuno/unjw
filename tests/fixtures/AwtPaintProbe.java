import java.awt.*;
import java.awt.geom.*;
import java.awt.image.*;

public class AwtPaintProbe {
    static void directDrawing() {
        try { new ScrollPane(); throw new AssertionError(); }
        catch (HeadlessException expected) {}
        try { new Scrollbar(); throw new AssertionError(); }
        catch (HeadlessException expected) {}
        Canvas detached = new Canvas();
        check(detached.getGraphics() == null);
        detached.addNotify();
        check(detached.getGraphics() == null);
        detached.removeNotify();
        BufferedImage target = new BufferedImage(28, 21, BufferedImage.TYPE_INT_ARGB);
        Panel root = new Panel(null) {
            public Graphics getGraphics() { return target.getGraphics(); }
        };
        root.setSize(28, 21);
        Container middle = new Container();
        middle.setBounds(3, 4, 13, 10);
        Component child = new Component() {};
        child.setBounds(7, 2, 9, 6);
        child.setFont(new Font("Dialog", Font.PLAIN, 16));
        middle.add(child);
        root.add(middle);
        check(child.getGraphics() == null);
        root.addNotify();
        Graphics g = child.getGraphics();
        check(g != null && child.getFont().equals(g.getFont()));
        g.setColor(Color.RED);
        g.fillRect(-3, -3, 40, 40);
        g.dispose();
        for (int y = 0; y < 21; y++) for (int x = 0; x < 28; x++) {
            boolean inside = x >= 10 && x < 16 && y >= 6 && y < 12;
            check(target.getRGB(x, y) == (inside ? Color.RED.getRGB() : 0));
        }
        root.removeNotify();
        check(child.getGraphics() == null);
    }

    static class Repaints extends Panel {
        boolean recording;
        Repaints() { super(null); }
        public void repaint(long delay, int x, int y, int w, int h) {
            if (recording)
                System.out.println("repaint " + delay + " " + x + " " + y + " " + w + " " + h);
        }
    }

    static void notifications() {
        Repaints parent = new Repaints();
        parent.setSize(33, 25);
        Component child = new Component() {};
        child.setBounds(3, 7, 12, 9);
        parent.add(child);
        parent.addNotify();
        parent.recording = true;
        parent.repaint();
        parent.repaint(11L);
        parent.repaint(-1, 4, 6, 0);
        child.repaint(27, -2, -3, 8, 29);
        child.repaint(1, -7, -4, 7, 12);
        child.repaint();
        ImageObserver observer = child;
        for (int flags : new int[] {1, 2, 4, 8, 16, 32, 64, 128, 8|16, 8|128, 32|128}) {
            System.out.println(flags + " child " + observer.imageUpdate(null, flags, 1, 2, 3, 4));
            System.out.println(flags + " parent " + parent.imageUpdate(null, flags, 0, 0, 1, 1));
        }
        parent.recording = false;
        parent.removeNotify();
    }

    static void check(boolean ok) {
        if (!ok) throw new AssertionError();
    }

    static void sample(Paint paint, AffineTransform tx) {
        RenderingHints hints = new RenderingHints(RenderingHints.KEY_INTERPOLATION,
                RenderingHints.VALUE_INTERPOLATION_NEAREST_NEIGHBOR);
        Rectangle r = new Rectangle(-3, -1, 14, 3);
        PaintContext context = paint.createContext(ColorModel.getRGBdefault(), r, r, tx, hints);
        tx.setToIdentity();
        Raster tile = context.getRaster(r.x, r.y, r.width, r.height);
        System.out.println(paint.getTransparency());
        for (int y = 0; y < r.height; y++) {
            for (int x = 0; x < r.width; x++) {
                System.out.println(context.getColorModel().getRGB(tile.getDataElements(x, y, null)));
            }
        }
        context.dispose();
    }

    static class Tile extends Component {
        final String label;
        Tile(String name, Color ink) { label = name; setForeground(ink); }
        public void paint(Graphics g) {
            Rectangle r = g.getClipBounds();
            System.out.println("paint " + label + " " + r.x + " " + r.y + " " + r.width + " " + r.height);
            g.fillRect(-5, -5, 40, 40);
            g.setColor(Color.BLACK);
            g.translate(20, 20);
        }
        public void print(Graphics g) {
            System.out.println("print " + label);
            super.print(g);
        }
    }

    static class Sheet extends Panel {
        boolean fail;
        Sheet() { super(null); }
        public void paint(Graphics g) {
            if (fail) throw new IllegalArgumentException();
            super.paint(g);
        }
    }

    static void components() {
        BufferedImage image = new BufferedImage(40, 32, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        g.setColor(Color.GREEN);
        g.setClip(5, 6, 18, 12);
        Sheet sheet = new Sheet();
        sheet.setBounds(12, 15, 30, 24);
        Tile front = new Tile("front", Color.RED);
        Tile back = new Tile("back", Color.BLUE);
        front.setBounds(2, 3, 12, 10);
        back.setBounds(9, 8, 20, 15);
        sheet.add(front);
        sheet.add(back);
        Tile hidden = new Tile("hidden", Color.BLACK);
        hidden.setBounds(4, 4, 8, 8);
        hidden.setVisible(false);
        sheet.add(hidden);
        Tile outside = new Tile("outside", Color.YELLOW);
        outside.setBounds(0, 0, 3, 3);
        sheet.add(outside);
        sheet.paintAll(g);
        check(image.getRGB(10, 9) == 0);
        sheet.addNotify();
        sheet.paintAll(g);
        check(image.getRGB(10, 9) == Color.RED.getRGB());
        check(image.getRGB(20, 14) == Color.BLUE.getRGB());
        check(image.getRGB(4, 7) == 0 && image.getRGB(23, 14) == 0);
        sheet.setComponentZOrder(back, 0);
        sheet.paintComponents(g);
        check(image.getRGB(10, 9) == Color.BLUE.getRGB());
        sheet.printAll(g);
        sheet.printComponents(g);
        sheet.fail = true;
        try { sheet.printAll(g); throw new AssertionError(); }
        catch (IllegalArgumentException expected) {}
        sheet.fail = false;
        sheet.update(g);
        check(g.getColor().equals(Color.GREEN) && g.getClipBounds().equals(new Rectangle(5, 6, 18, 12)));
        sheet.removeNotify();
        Canvas clear = new Canvas();
        clear.setSize(14, 12);
        g.setBackground(Color.YELLOW);
        clear.update(g);
        check(image.getRGB(10, 9) == Color.YELLOW.getRGB());
        g.dispose();
    }

    static void offscreen(boolean reference) throws AWTException, InterruptedException {
        Canvas canvas = new Canvas();
        check(canvas.getColorModel() == ColorModel.getRGBdefault());
        check(canvas.createImage(3, 2) == null && canvas.createVolatileImage(3, 2) == null);
        BufferedImage source = new BufferedImage(3, 2, BufferedImage.TYPE_INT_RGB);
        Image result = canvas.createImage(source.getSource());
        MediaTracker tracker = new MediaTracker(canvas);
        tracker.addImage(result, 1);
        tracker.waitForAll();
        check(!tracker.isErrorAny());
        check(result.getWidth(null) == 3 && result.getHeight(null) == 2);
        canvas.addNotify();
        check(canvas.createImage(0, 0) == null && canvas.createVolatileImage(3, 2) == null);
        canvas.removeNotify();
        Panel parent = new Panel(null) {
            public Image createImage(int w, int h) {
                return new BufferedImage(w, h, BufferedImage.TYPE_INT_RGB);
            }
            public VolatileImage createVolatileImage(int w, int h) {
                return source.createGraphics().getDeviceConfiguration().createCompatibleVolatileImage(w, h);
            }
        };
        Component child = new Component() {};
        parent.add(child);
        check(child.createImage(2, 3) == null);
        parent.addNotify();
        check(child.createImage(2, 3).getHeight(null) == 3);
        check(child.createVolatileImage(4, 6, new ImageCapabilities(false)).getWidth() == 4);
        // JDK-8137047. OpenJDK ignores the requested acceleration.
        try {
            VolatileImage image = child.createVolatileImage(4, 6, new ImageCapabilities(true));
            check(image.getWidth() == 4 && (reference || image.getCapabilities().isAccelerated()));
        } catch (AWTException unavailable) {
            check(!reference);
        }
        parent.removeNotify();
        check(child.createVolatileImage(4, 6) == null);
    }

    public static void main(String[] args) throws AWTException, InterruptedException {
        notifications();
        if (args.length > 0 && "notifications".equals(args[0])) return;
        directDrawing();
        offscreen(args.length > 0 && "reference".equals(args[0]));
        components();
        Point2D a = new Point2D.Double(0, 0);
        Point2D b = new Point2D.Double(4, 0);
        Color end = new Color(17, 35, 128, 97);
        GradientPaint gradient = new GradientPaint(a, Color.RED, b, end, true);
        a.setLocation(-5, -5);
        gradient.getPoint2().setLocation(-1, -1);
        check(gradient.getPoint1().getX() == 0 && gradient.getPoint2().getX() == 4);
        check(gradient.getColor1() == Color.RED && gradient.getColor2() == end && gradient.isCyclic());
        sample(gradient, AffineTransform.getTranslateInstance(1, 0));
        sample(new GradientPaint(0, 0, Color.BLUE, 4, 0, Color.WHITE),
                AffineTransform.getScaleInstance(2, 1));
        sample(new GradientPaint(0, 0, Color.BLUE, 0, 4, Color.WHITE, true), new AffineTransform());
        sample(new GradientPaint(b, end, b, Color.WHITE), new AffineTransform());
        try {
            new GradientPaint(1, 1, null, 2, 2, end);
            throw new AssertionError();
        } catch (NullPointerException expected) {}

        BufferedImage img = new BufferedImage(2, 2, BufferedImage.TYPE_INT_ARGB);
        img.setRGB(0, 0, 0xff123456);
        img.setRGB(1, 0, 0xfffedcba);
        img.setRGB(0, 1, 0xff345678);
        Rectangle2D rect = new Rectangle2D.Double(1, 0, 4, 2);
        TexturePaint tex = new TexturePaint(img, rect);
        rect.setRect(0, 0, 1, 1);
        tex.getAnchorRect().setRect(0, 0, 2, 2);
        check(tex.getImage() == img && tex.getAnchorRect().getWidth() == 4);
        sample(tex, AffineTransform.getTranslateInstance(2, 0));
    }
}
