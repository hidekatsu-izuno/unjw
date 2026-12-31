import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.border.*;
import javax.swing.plaf.*;

public class SwingTitle {
    static void dimensions(TitledBorder b, JComponent panel) {
        Insets i = new Insets(1, 2, 3, 4);
        System.out.println(b.getBorderInsets(panel, i) == i);
        Dimension d = b.getMinimumSize(panel);
        System.out.println(i.top + "/" + i.left + "/" + i.bottom + "/" + i.right
                + "/" + d.height + "/" + (d.width > 0)
                + "/" + b.getBaselineResizeBehavior(panel));
    }
    public static void main(String[] args) {
        JPanel p = new JPanel();
        Font font = new Font("Dialog", Font.PLAIN, 12);
        Border edge = new EmptyBorder(3, 4, 5, 6);
        TitledBorder b = BorderFactory.createTitledBorder(edge);
        System.out.println(b.getTitle().length() + "/" + b.getTitleJustification() + "/" + b.getTitlePosition());
        dimensions(b, p);
        b.setTitleFont(font);
        b.setTitleColor(Color.BLUE);
        b.setTitle("Label");
        System.out.println((b.getTitleFont() == font) + "/" + (b.getTitleColor() == Color.BLUE));
        for (int pos = 1; pos <= 6; pos++) {
            b.setTitlePosition(pos);
            dimensions(b, p);
            System.out.println(b.getBaseline(p, 100, 65) - b.getBaseline(p, 100, 45));
        }
        for (int pos : new int[]{-1, 7}) {
            try { b.setTitlePosition(pos); }
            catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        }
        try { b.setTitleJustification(6); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { b.getBaseline(p, -1, 0); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        TitledBorder nested = new BorderUIResource.TitledBorderUIResource(b, "More",
                TitledBorder.CENTER, TitledBorder.TOP, font, Color.BLUE);
        dimensions(nested, p);
        TitledBorder simple = BorderFactory.createTitledBorder("Default");
        System.out.println(simple.getBorder() instanceof LineBorder);
        System.out.println(simple.getTitleFont().getSize() + "/" + simple.getTitleColor().getRGB());
        UIManager.put("TitledBorder.border", edge);
        UIManager.put("TitledBorder.position", "below_bottom");
        System.out.println((simple.getBorder() == edge) + "/" + simple.getBaselineResizeBehavior(p));
        System.out.println(edge instanceof AbstractBorder ?
                ((AbstractBorder)edge).getBaselineResizeBehavior(p) : null);
        BufferedImage img = new BufferedImage(120, 48, BufferedImage.TYPE_INT_ARGB);
        Graphics g = img.getGraphics();
        g.setColor(Color.PINK);
        TitledBorder line = BorderFactory.createTitledBorder(new LineBorder(Color.RED), "text",
                TitledBorder.LEFT, TitledBorder.TOP, font, Color.BLACK);
        line.paintBorder(p, g, 0, 0, 120, 48);
        System.out.println(img.getRGB(2, 30) + "/" + img.getRGB(60, 45) + "/" + g.getColor().getRGB());
        g.dispose();
    }
}
