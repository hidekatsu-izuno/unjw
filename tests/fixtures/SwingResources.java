import java.awt.*;
import javax.swing.*;
import javax.swing.border.*;
import javax.swing.plaf.*;

public class SwingResources {
    public static void main(String[] args) {
        Dimension d = new DimensionUIResource(12, 34);
        Insets i = new InsetsUIResource(1, 2, 3, 4);
        System.out.println((d instanceof UIResource) + " " + d.width + " " + d.height);
        Color color = new ColorUIResource(new Color(11, 22, 33, 44));
        System.out.println(color.getRGB() + " " + new ColorUIResource(3, 8, 13).getRGB());
        System.out.println(new FontUIResource("Dialog", Font.BOLD, 18).getSize());
        EmptyBorder empty = new EmptyBorder(i);
        i.left = 999;
        System.out.println(empty.getBorderInsets().left);
        System.out.println(empty.getBorderInsets(null, i) == i);
        Border border = new BorderUIResource(empty);
        System.out.println(border.getBorderInsets(null).top + " " + border.isBorderOpaque());
        System.out.println(empty.getInteriorRectangle(null, 8, 5, 14, 19));
        System.out.println(AbstractBorder.getInteriorRectangle(null, null, 1, 2, 3, 4));
        System.out.println(BorderFactory.createEmptyBorder(3, 1, 4, 1).getBorderInsets(null).bottom);
        System.out.println(BorderFactory.createEmptyBorder() == BorderFactory.createEmptyBorder());
        System.out.println(BorderUIResource.getEtchedBorderUIResource() == BorderUIResource.getEtchedBorderUIResource());
        System.out.println(((BevelBorder)BorderUIResource.getLoweredBevelBorderUIResource()).getBevelType());
        System.out.println(((BevelBorder)BorderUIResource.getRaisedBevelBorderUIResource()).getBevelType());
        System.out.println(((LineBorder)BorderUIResource.getBlackLineBorderUIResource()).getLineColor() == Color.black);
        Icon icon = new IconUIResource(new Icon() {
            public int getIconHeight() { return 7; }
            public int getIconWidth() { return 9; }
            public void paintIcon(Component c, Graphics g, int x, int y) {
                System.out.println(x + "/" + y);
            }
        });
        System.out.println(icon.getIconWidth() + " " + icon.getIconHeight());
        icon.paintIcon(null, null, 3, 4);
        try { new IconUIResource(null); }
        catch (IllegalArgumentException expected) { System.out.println("null"); }
    }
}
