import java.awt.BasicStroke;
import java.awt.Graphics2D;
import java.awt.Color;
import java.awt.geom.AffineTransform;
import java.awt.geom.Area;
import java.awt.geom.GeneralPath;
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

    static int gaps(int[] a, int w, int h) {
        int n = 0;
        for (int row = 0; row < h + w; row++) {
            int from = row < h ? row * w : row - h;
            int step = row < h ? 1 : w;
            int to = from + step * ((row < h ? w : h) - 1);
            while (from <= to && a[from] == 0) from += step;
            while (from <= to && a[to] == 0) to -= step;
            for (int j = from; j <= to; j += step) if (a[j] == 0) n++;
        }
        return n;
    }
    // JDK-6632862
    static void transformed() {
        GeneralPath p = new GeneralPath();
        p.moveTo(4.4094186f,47.798046f);
        p.curveTo(4.4094186f,47.377647f,3.992393f,47.03684f,3.4778786f,47.03684f);
        p.curveTo(2.9633641f,47.03684f,2.5463383f,47.3776f,2.5463383f,47.798046f);
        p.curveTo(2.5463383f,48.218395f,2.963416f,48.559254f,3.4778786f,48.559254f);
        p.curveTo(3.9923408f,48.559254f,4.4094186f,48.218445f,4.4094186f,47.798046f);
        p.closePath();
        BufferedImage im = new BufferedImage(500, 500, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = im.createGraphics();
        g.setTransform(new AffineTransform(245.584756349729,0,0,-267.5511380776864,
                                           -620.1139499239824,13027.42158410122));
        g.setColor(Color.RED);
        g.fill(p);
        g.setStroke(new BasicStroke(1.7589447E-4f));
        g.setColor(Color.BLACK);
        g.draw(p);
        g.dispose();
        if (gaps(im.getRGB(0, 0, 500, 500, null, 0, 500), 500, 500) != 0
                || im.getRGB(234, 239) != Color.RED.getRGB() || count(im, 0, 0, 500, 500) < 140000)
            throw new AssertionError("gap between transformed fill and outline");
    }

    // JDK-6357406
    static void symmetry() {
        for (int i = 1; i <= 100; i++) {
            double r = i / 10.0;
            Ellipse2D e = new Ellipse2D.Double(12 - r, 12 - r, 2 * r, 2 * r);
            for (int pass = 0; pass < 2; pass++) {
                if (pass == 1 && i % 10 != 0 && i != 59) continue;
                BufferedImage im = new BufferedImage(25, 25, BufferedImage.TYPE_INT_ARGB);
                Graphics2D g = im.createGraphics();
                g.draw(pass == 0 ? e : new Area(e));
                g.dispose();
                for (int y = 0; y < 25; y++) for (int x = 0; x < 25; x++) {
                    int pixel = im.getRGB(x, y);
                    if (pixel != im.getRGB(24 - x, y) || pixel != im.getRGB(x, 24 - y))
                        throw new AssertionError("asymmetric ellipse " + r);
                }
            }
        }
    }

    public static void main(String[] args) {
        transformed();
        symmetry();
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
