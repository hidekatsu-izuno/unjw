import java.awt.BasicStroke;
import java.awt.Graphics2D;
import java.awt.geom.Ellipse2D;
import java.awt.geom.Rectangle2D;
import java.awt.image.BufferedImage;

public class ScaledStrokeProbe {
    static int count(BufferedImage image, int x, int y, int w, int h) {
        int pixels = 0;
        for (int j = y; j < y + h; j++) for (int i = x; i < x + w; i++)
            if (image.getRGB(i, j) != 0) pixels++;
        return pixels;
    }

    // JDK-6526795
    static BufferedImage line(int offset) {
        BufferedImage image = new BufferedImage(140, 50, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        g.translate(-offset, 0);
        g.setStroke(new BasicStroke(2));
        g.drawLine(offset + 10, 20, offset + 110, 20);
        g.dispose();
        return image;
    }

    public static void main(String[] args) {
        BufferedImage a = line(0), b = line(1 << 29);
        if (count(a, 0, 0, 140, 50) == 0) throw new AssertionError("empty line");
        for (int y = 0; y < 50; y++) for (int x = 0; x < 140; x++)
            if (a.getRGB(x, y) != b.getRGB(x, y)) throw new AssertionError("translated line");

        // JDK-4404179, JDK-6294396
        for (int scale : new int[]{1, 10000}) {
            BufferedImage image = new BufferedImage(300, 300, BufferedImage.TYPE_INT_ARGB);
            Graphics2D g = image.createGraphics();
            g.scale(scale, scale);
            g.setStroke(new BasicStroke(1f / scale));
            g.draw(new Ellipse2D.Double(70.0 / scale, 70.0 / scale, 210.0 / scale, 210.0 / scale));
            g.dispose();
            if (count(image, 94, 94, 14, 14) == 0 || count(image, 117, 117, 12, 12) != 0)
                throw new AssertionError("flattened curve " + scale);
        }

        // JDK-4178729. A reduced outline must still cover device pixels.
        for (BasicStroke pen : new BasicStroke[]{new BasicStroke(), new BasicStroke(8),
                new BasicStroke(1, BasicStroke.CAP_BUTT, BasicStroke.JOIN_MITER,
                        10, new float[]{6, 4}, 0)}) {
            BufferedImage scaled = new BufferedImage(16, 16, BufferedImage.TYPE_INT_ARGB);
            Graphics2D small = scaled.createGraphics();
            small.setPaint(new java.awt.GradientPaint(0, 0, java.awt.Color.BLACK, 100, 0, java.awt.Color.RED));
            small.setStroke(pen);
            small.scale(.0625, .0625);
            small.draw(new Rectangle2D.Double(16, 16, 144, 112));
            if (small.getStroke() != pen || count(scaled, 0, 0, 16, 16) == 0)
                throw new AssertionError("missing scaled outline");
            small.dispose();
        }

        // JDK-6694701
        BufferedImage image = new BufferedImage(300, 300, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        g.scale(1e7, 1e7);
        g.translate(-200, -30);
        g.setStroke(new BasicStroke(6e-7f));
        g.draw(new Rectangle2D.Double(200.00001, 30.00001, .00001, .00001));
        g.dispose();
        if (count(image, 97, 120, 6, 60) < 300 || count(image, 110, 110, 80, 80) != 0)
            throw new AssertionError("scaled rectangle");
    }
}
