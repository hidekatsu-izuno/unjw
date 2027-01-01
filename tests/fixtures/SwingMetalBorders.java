import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.border.*;
import javax.swing.plaf.*;
import javax.swing.plaf.metal.*;

public class SwingMetalBorders {
    static void show(Border b, Component c) {
        Insets i = b.getBorderInsets(c);
        System.out.println(i.top + "/" + i.left + "/" + i.bottom + "/" + i.right);
    }
    public static void main(String[] args) {
        JButton b = new JButton();
        b.setMargin(new Insets(4,5,6,7));
        Border button = MetalBorders.getButtonBorder();
        System.out.println((button == MetalBorders.getButtonBorder()) + "/" + (button instanceof UIResource) +
                "/" + (MetalBorders.getToggleButtonBorder() != button) +
                "/" + (MetalBorders.getDesktopIconBorder() != MetalBorders.getDesktopIconBorder()));
        show(button,b);
        show(MetalBorders.getTextFieldBorder(),b);
        show(MetalBorders.getTextBorder(),b);
        show(MetalBorders.getDesktopIconBorder(),b);
        show(new MetalBorders.MenuBarBorder(),null);
        show(new MetalBorders.MenuItemBorder(),null);
        show(new MetalBorders.PopupMenuBorder(),null);
        show(new MetalBorders.TableHeaderBorder(),null);
        show(new MetalBorders.InternalFrameBorder(),null);
        show(new MetalBorders.OptionDialogBorder(),null);
        show(new MetalBorders.PaletteBorder(),null);
        JToolBar t = new JToolBar();
        t.setMargin(new Insets(1,2,3,4));
        Border tool = new MetalBorders.ToolBarBorder();
        show(tool,t);
        t.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        show(tool,t);
        t.setOrientation(JToolBar.VERTICAL);
        show(tool,t);
        t.setFloatable(false);
        show(tool,t);
        BufferedImage img = new BufferedImage(32,22,BufferedImage.TYPE_INT_ARGB);
        Graphics g = img.getGraphics();
        new MetalBorders.ButtonBorder().paintBorder(b,g,2,3,21,14);
        System.out.println((img.getRGB(2,3) != 0) + "/" + (img.getRGB(8,8) == 0));
        new MetalBorders.PopupMenuBorder().paintBorder(b,g,0,0,32,22);
        System.out.println((img.getRGB(0,0) != 0) + "/" + (img.getRGB(31,21) != 0));
        g.dispose();
    }
}
