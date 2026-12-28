import java.awt.geom.Arc2D;
import java.awt.geom.Area;
import java.awt.geom.PathIterator;
import java.awt.image.BufferedImage;

public class LargeArcProbe {
    // JDK-4253189. The two pies share radial edges up to the inner arc.
    private static void annulus(int start, int extent) {
        Area band = new Area(new Arc2D.Double(-50, 30, 240, 240, start, extent, Arc2D.PIE));
        band.subtract(new Area(new Arc2D.Double(20, 100, 100, 100, start, extent, Arc2D.PIE)));
        BufferedImage image = new BufferedImage(210, 180, BufferedImage.TYPE_INT_ARGB);
        java.awt.Graphics2D g = image.createGraphics();
        g.setRenderingHint(java.awt.RenderingHints.KEY_RENDERING, java.awt.RenderingHints.VALUE_RENDER_SPEED);
        g.draw(band);
        g.dispose();
        int pixels = 0;
        for (int y = 0; y < image.getHeight(); y++) {
            for (int x = 0; x < image.getWidth(); x++) {
                if ((image.getRGB(x, y) >>> 24) == 0) continue;
                pixels++;
                int dx = x - 70, dy = y - 150;
                if (dx * dx + dy * dy < 47 * 47)
                    throw new AssertionError("radial spike " + start + " at " + x + "," + y);
            }
        }
        if (pixels == 0) throw new AssertionError("missing annulus");
    }

    // JDK-5015743
    public static void main(String[] args) {
        annulus(3, 49);
        annulus(18, 35);
        for (double start : new double[]{Float.MAX_VALUE, -Float.MAX_VALUE, Double.MAX_VALUE, 1e20}) {
            for (double extent : new double[]{360, 90, -135}) {
                Arc2D arc = new Arc2D.Double(2, 2, 40, 40, start, extent, Arc2D.PIE);
                Arc2D reduced = new Arc2D.Double(2, 2, 40, 40, start % 360, extent, Arc2D.PIE);
                if (arc.getAngleStart() != start || arc.getStartPoint().distance(reduced.getStartPoint()) > 1e-8
                        || arc.getEndPoint().distance(reduced.getEndPoint()) > 1e-8)
                    throw new AssertionError("arc endpoints " + start);
                PathIterator a = arc.getPathIterator(null), b = reduced.getPathIterator(null);
                double[] x = new double[6], y = new double[6];
                while (!a.isDone()) {
                    if (b.isDone() || a.currentSegment(x) != b.currentSegment(y))
                        throw new AssertionError("segment");
                    for (int i = 0; i < 6; i++)
                        if (!(Math.abs(x[i] - y[i]) < 1e-8)) throw new AssertionError("control point");
                    a.next();
                    b.next();
                }
                if (!b.isDone()) throw new AssertionError("short arc");
                if (extent == 360) {
                    BufferedImage image = new BufferedImage(44, 44, BufferedImage.TYPE_INT_ARGB);
                    java.awt.Graphics2D g = image.createGraphics();
                    g.fill(arc);
                    g.dispose();
                    for (int j = 12; j <= 32; j++)
                        for (int i = 12; i <= 32; i++)
                            if (image.getRGB(i, j) == 0) throw new AssertionError("collapsed ellipse");
                }
            }
        }
    }
}
