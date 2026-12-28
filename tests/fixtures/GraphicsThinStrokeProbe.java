import java.awt.Color;
import java.awt.Graphics2D;
import java.awt.geom.AffineTransform;
import java.awt.geom.Rectangle2D;
import java.awt.image.BufferedImage;

public class GraphicsThinStrokeProbe {
    // JDK-8267596
    static void diagonal(int alpha, int start, int end) {
        BufferedImage image = new BufferedImage(50, 50, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        g.setColor(new Color(0, 0, 0, alpha));
        g.drawLine(start, 49, end, 0);
        g.dispose();
        for (int y = 0; y < 50; y++) {
            for (int x = 0; x < 50; x++) {
                int expected = (start == 0 ? x + y == 49 : x == y) ? alpha : 0;
                if (image.getRGB(x, y) >>> 24 != expected)
                    throw new AssertionError("diagonal " + x + "," + y);
            }
        }
    }

    // JDK-8204520 and JDK-8265834
    static void reduced(boolean line, boolean clipped, boolean legacy) {
        BufferedImage image = new BufferedImage(110, 300, BufferedImage.TYPE_INT_RGB);
        Graphics2D g = image.createGraphics();
        g.setColor(Color.RED);
        if (line) {
            g.setTransform(new AffineTransform(.5, 0, 0, .5, 100, 100));
            if (clipped) g.setClip(new Rectangle2D.Double(-1, 0, 2, 386));
            g.drawLine(0, 0, 0, 385);
        } else {
            g.setTransform(new AffineTransform(.2, 0, 0, .2, 20, 20));
            if (clipped) g.setClip(0, 0, 162, 147);
            g.drawRect(0, 0, 161, 146);
        }
        g.dispose();
        for (int y = 0; y < image.getHeight(); y++) {
            for (int x = 0; x < image.getWidth(); x++) {
                boolean edge = line ? x == 100 && y >= 100 && y <= 292
                        : x >= 20 && x <= 52 && y >= 20 && y <= 49
                                && (x == 20 || x == 52 || y == 20 || y == 49);
                if (clipped && !legacy && (line || x == 52 || y == 49)) edge = false;
                if (image.getRGB(x, y) != (edge ? 0xffff0000 : 0xff000000))
                    throw new AssertionError("line=" + line + " clipped=" + clipped + " at " + x + "," + y);
            }
        }
    }

    // JDK-8047070: compare the horizontal and vertical pairs in SmallPrimitives.
    static void smallPrimitives() {
        for (int kind = 0; kind < 3; kind++) {
            for (int thin = 0; thin <= (kind == 2 ? 2 : 1); thin++) {
                for (boolean vertical : new boolean[]{false, true}) {
                    int w = vertical ? thin : 10, h = vertical ? 10 : thin;
                    int edge = kind == 2 ? 0 : 1;
                    BufferedImage b = new BufferedImage(14, 14, BufferedImage.TYPE_INT_ARGB);
                    Graphics2D g = b.createGraphics();
                    g.setColor(new Color(0, 0, 0, 128));
                    if (kind == 0) g.drawRoundRect(1, 1, w, h, 4, 4);
                    if (kind == 1) g.drawOval(1, 1, w, h);
                    if (kind == 2) g.fillOval(1, 1, w, h);
                    g.dispose();
                    for (int y = 0; y < 14; y++) {
                        for (int x = 0; x < 14; x++) {
                            boolean inside = x > 0 && y > 0 && x <= w + edge && y <= h + edge;
                            if ((b.getRGB(x, y) >>> 24) != (inside ? 128 : 0))
                                throw new AssertionError(kind + " " + w + "x" + h + " at " + x + "," + y);
                        }
                    }
                }
            }
        }
    }

    public static void main(String[] args) {
        smallPrimitives();
        for (int alpha : new int[]{128, 255}) {
            diagonal(alpha, 0, 49);
            diagonal(alpha, 49, 0);
        }
        for (boolean clipped : new boolean[]{false, true}) {
            reduced(false, clipped, args[0].equals("8"));
            reduced(true, clipped, args[0].equals("8"));
        }
    }
}
