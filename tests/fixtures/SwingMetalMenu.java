import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.metal.*;

public class SwingMetalMenu {
    public static void main(String[] args) {
        JMenuBar bar = new JMenuBar();
        System.out.println(MetalMenuBarUI.createUI(bar) != MetalMenuBarUI.createUI(bar));
        try {
            MetalMenuBarUI.createUI(null);
        } catch (NullPointerException ex) {
            System.out.println(ex.getMessage());
        }
        MetalMenuBarUI menu = new MetalMenuBarUI();
        bar.setUI(menu);
        try {
            menu.update(null, bar);
        } catch (NullPointerException ex) {
            System.out.println(ex.getMessage());
        }
        JSeparator sep = new JSeparator();
        MetalSeparatorUI ordinary = new MetalSeparatorUI();
        Dimension a = ordinary.getPreferredSize(sep);
        sep.setOrientation(SwingConstants.VERTICAL);
        Dimension b = ordinary.getPreferredSize(sep);
        JPopupMenu.Separator popup = new JPopupMenu.Separator();
        MetalPopupMenuSeparatorUI ui = new MetalPopupMenuSeparatorUI();
        Dimension c = ui.getPreferredSize(popup);
        System.out.println(a.width + "/" + a.height + "/" + b.width + "/" + b.height + "/" + c.width + "/" + c.height);
        popup.setForeground(Color.RED);
        popup.setBackground(Color.BLUE);
        popup.setSize(16,4);
        BufferedImage image = new BufferedImage(16,4,BufferedImage.TYPE_INT_RGB);
        Graphics g = image.getGraphics();
        ui.paint(g,popup);
        g.dispose();
        System.out.println((image.getRGB(5,1) == Color.RED.getRGB()) + "/" +
                (image.getRGB(5,2) == Color.BLUE.getRGB()) + "/" +
                (image.getRGB(0,3) == Color.BLUE.getRGB()));
    }
}
