import java.awt.Color;
import java.awt.Graphics2D;
import java.awt.image.BufferedImage;

public class GraphicsPolygonProbe {
    public static void main(String[] args) {
        BufferedImage target = new BufferedImage(24, 24, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = target.createGraphics();
        int[] xs = {0, 12, 12, 0};
        int[] ys = {0, 0, 12, 12};
        g.setColor(Color.GREEN);
        g.translate(3, 3);
        g.setClip(2, 2, 11, 11);
        g.fillPolygon(xs, ys, 4);
        System.out.println(target.getRGB(5, 6));
        System.out.println(target.getRGB(4, 6));
        System.out.println(target.getRGB(15, 6));
        g.setClip(null);
        g.setColor(Color.RED);
        g.drawPolyline(xs, ys, 4);
        System.out.println(target.getRGB(3, 8));
        System.out.println(target.getRGB(8, 3));
        g.drawPolygon(xs, ys, 4);
        System.out.println(target.getRGB(3, 8));
        System.out.println(target.getRGB(15, 8));
        System.out.println(target.getRGB(8, 15));
        g.dispose();

        // JDK-5061425. Small closed outlines must agree with their segments.
        for (int size = 2; size <= 16; size++) {
            int middle = 2 + size / 2, end = 2 + size;
            int[] x = {2, middle, end, middle}, y = {middle, 2, middle, end};
            BufferedImage polygon = new BufferedImage(21, 21, BufferedImage.TYPE_INT_ARGB);
            BufferedImage lines = new BufferedImage(21, 21, BufferedImage.TYPE_INT_ARGB);
            Graphics2D a = polygon.createGraphics(), b = lines.createGraphics();
            a.drawPolygon(x, y, 4);
            for (int i = 0; i < 4; i++) {
                int next = (i + 1) % 4;
                b.drawLine(x[i], y[i], x[next], y[next]);
            }
            a.dispose();
            b.dispose();
            if (!java.util.Arrays.equals(polygon.getRGB(0, 0, 21, 21, null, 0, 21),
                    lines.getRGB(0, 0, 21, 21, null, 0, 21)))
                throw new AssertionError("polygon endpoints " + size);
        }
    }
}
