import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.border.*;
import javax.swing.plaf.*;

public class SwingBorders {
    static class Edge extends AbstractBorder {
        public Insets getBorderInsets(Component c, Insets insets) {
            insets.set(1, 2, 3, 4);
            return insets;
        }
        public void paintBorder(Component c, Graphics g, int x, int y, int w, int h) {
            System.out.println("paint/" + x + "/" + y + "/" + w + "/" + h);
        }
    }
    public static void main(String[] args) {
        LineBorder line = (LineBorder)BorderFactory.createLineBorder(Color.RED, 3, true);
        System.out.println((line.getLineColor() == Color.RED) + "/" + line.getThickness() + "/" + line.getRoundedCorners() + "/" + line.isBorderOpaque());
        System.out.println(LineBorder.createGrayLineBorder() == LineBorder.createGrayLineBorder());
        LineBorder black = (LineBorder)LineBorder.createBlackLineBorder();
        System.out.println(black.getLineColor().getRGB() + "/" + black.isBorderOpaque());
        AbstractBorder decorated = BorderFactory.createCompoundBorder(line, new Edge());
        Insets insets = new Insets(4, 2, 9, 8);
        System.out.println(decorated.getBorderInsets(null, insets) == insets);
        System.out.println(insets.top + "/" + insets.left + "/" + insets.bottom + "/" + insets.right);
        System.out.println(decorated.isBorderOpaque() + "/" + BorderFactory.createCompoundBorder().isBorderOpaque());
        Border edge = new BorderUIResource.LineBorderUIResource(Color.BLUE, 2);
        CompoundBorder ui = new BorderUIResource.CompoundBorderUIResource(edge, black);
        System.out.println(ui.isBorderOpaque() + "/" + (ui.getOutsideBorder() == edge) + "/" + (ui.getInsideBorder() == black));
        System.out.println(ui.getBorderInsets(null).left);
        BufferedImage image = new BufferedImage(50, 40, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        g.setColor(Color.GREEN);
        decorated.paintBorder(null, g, 2, 4, 28, 24);
        System.out.println(g.getColor().getRGB() + "/" + image.getRGB(10, 5) + "/" + image.getRGB(10, 16));
        g.dispose();
    }
}
