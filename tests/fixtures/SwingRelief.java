import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.border.*;
import javax.swing.plaf.*;

public class SwingRelief {
    public static void main(String[] args) {
        Border raised = BorderFactory.createRaisedBevelBorder();
        System.out.println(raised == BorderFactory.createBevelBorder(BevelBorder.RAISED));
        System.out.println(BorderFactory.createSoftBevelBorder(8) == null);
        try { BorderFactory.createEtchedBorder(3); }
        catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        BevelBorder bevel = new BorderUIResource.BevelBorderUIResource(1, Color.RED, Color.BLUE);
        System.out.println(bevel.getBevelType() + "/" + bevel.getHighlightInnerColor().getRGB() + "/" + bevel.getShadowOuterColor().getRGB());
        EtchedBorder etched = new BorderUIResource.EtchedBorderUIResource(Color.WHITE, Color.BLACK);
        System.out.println(etched.getEtchType() + "/" + etched.getHighlightColor().getRGB());
        JPanel panel = new JPanel();
        panel.setBackground(new Color(60, 70, 80));
        System.out.println(((BevelBorder)raised).getShadowInnerColor(panel).getRGB());
        for (Border edge : new Border[]{
            BorderFactory.createBevelBorder(1, Color.RED, Color.GREEN, Color.BLUE, Color.YELLOW),
            BorderFactory.createSoftBevelBorder(1, Color.RED, Color.GREEN, Color.BLUE, Color.YELLOW),
            BorderFactory.createRaisedSoftBevelBorder(), etched
        }) {
            BufferedImage image = new BufferedImage(32, 32, BufferedImage.TYPE_INT_ARGB);
            Graphics g = image.getGraphics();
            g.setColor(Color.PINK);
            edge.paintBorder(panel, g, 2, 3, 22, 18);
            System.out.println(edge.getBorderInsets(panel).left + "/" + edge.isBorderOpaque());
            System.out.println(image.getRGB(6, 3) + "/" + image.getRGB(7, 4) + "/" + g.getColor().getRGB());
            g.dispose();
        }
    }
}
