import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.border.*;

public class SwingStroke {
    public static void main(String[] args) {
        BasicStroke stroke = new BasicStroke(2.25f);
        StrokeBorder edge = (StrokeBorder)BorderFactory.createStrokeBorder(stroke, Color.RED);
        System.out.println((edge.getStroke() == stroke) + "/" + (edge.getPaint() == Color.RED));
        System.out.println(edge.getBorderInsets(null).left + "/" + edge.isBorderOpaque());
        try { new StrokeBorder(null); }
        catch (NullPointerException ex) { System.out.println(ex.getMessage()); }
        System.out.println(BorderFactory.createDashedBorder(null) == BorderFactory.createDashedBorder(null, 1, 1));
        StrokeBorder dashed = (StrokeBorder)BorderFactory.createDashedBorder(Color.RED, 3, 4, 2, true);
        float[] pattern = dashed.getStroke().getDashArray();
        System.out.println(pattern[0] + "/" + pattern[1] + "/" + dashed.getStroke().getEndCap() + "/" + dashed.getStroke().getLineJoin());
        for (int i = 0; i < 3; i++) {
            try { BorderFactory.createDashedBorder(null, i == 0 ? 0 : 1, i == 1 ? 0 : 1, i == 2 ? -1 : 0, false); }
            catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        }
        BufferedImage image = new BufferedImage(40, 30, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        g.setColor(Color.BLUE);
        edge.paintBorder(null, g, 2, 2, 30, 22);
        // Fractional edges have different coverage in the two AWT rasterizers.
        // Compare every pixel with the public AWT operation on the same backend.
        BufferedImage expected = new BufferedImage(40, 30, BufferedImage.TYPE_INT_ARGB);
        Graphics2D awt = expected.createGraphics();
        awt.setStroke(stroke);
        awt.setPaint(Color.RED);
        awt.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON);
        awt.draw(new java.awt.geom.Rectangle2D.Float(3.125f, 3.125f, 27.75f, 19.75f));
        awt.dispose();
        for (int y = 0; y < 30; y++) {
            for (int x = 0; x < 40; x++) {
                if (image.getRGB(x, y) != expected.getRGB(x, y))
                    throw new AssertionError("Unexpected coverage at " + x + "," + y);
            }
        }
        System.out.println(g.getColor().getRGB() + "/" + (image.getRGB(12, 2) >>> 24 > 0)
                + "/" + image.getRGB(12, 3) + "/" + image.getRGB(10, 9));
        g.dispose();
    }
}
