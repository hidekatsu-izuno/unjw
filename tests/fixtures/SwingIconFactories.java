import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.BasicIconFactory;
import javax.swing.plaf.metal.*;

public class SwingIconFactories {
    static void size(Icon i) {
        if (i == null) { System.out.println("-"); return; }
        System.out.println(i.getIconWidth() + "x" + i.getIconHeight() + ":" + (i instanceof javax.swing.plaf.UIResource));
    }
    public static void main(String[] args) {
        size(BasicIconFactory.createEmptyFrameIcon());
        size(BasicIconFactory.getCheckBoxIcon());
        size(BasicIconFactory.getRadioButtonIcon());
        size(BasicIconFactory.getCheckBoxMenuItemIcon());
        size(BasicIconFactory.getRadioButtonMenuItemIcon());
        size(BasicIconFactory.getMenuArrowIcon());
        size(MetalIconFactory.getMenuItemCheckIcon());
        size(MetalIconFactory.getInternalFrameCloseIcon(17));
        size(MetalIconFactory.getFileChooserHomeFolderIcon());
        size(MetalIconFactory.getTreeControlIcon(MetalIconFactory.DARK));
        size(MetalIconFactory.getTreeFolderIcon());
        size(MetalIconFactory.getTreeLeafIcon());
        size(new MetalIconFactory.PaletteCloseIcon());
        size(new MetalIconFactory.FolderIcon16());
        size(new MetalIconFactory.FileIcon16());
        size(new MetalCheckBoxIcon());
        size(new MetalComboBoxIcon());
        System.out.println(MetalIconFactory.getTreeFolderIcon() == MetalIconFactory.getTreeFolderIcon());
        System.out.println(BasicIconFactory.getCheckBoxIcon() == BasicIconFactory.getCheckBoxIcon());
        BufferedImage img = new BufferedImage(26, 26, BufferedImage.TYPE_INT_ARGB);
        Graphics g = img.getGraphics();
        g.setColor(Color.RED);
        BasicIconFactory.getMenuArrowIcon().paintIcon(new JMenu(), g, 4, 5);
        System.out.println(img.getRGB(5, 8) == Color.RED.getRGB());
        JMenuItem item = new JMenuItem();
        Icon check = BasicIconFactory.getCheckBoxMenuItemIcon();
        Icon radio = BasicIconFactory.getRadioButtonMenuItemIcon();
        for (boolean selected : new boolean[]{false, true}) {
            item.setSelected(selected);
            check.paintIcon(item, g, 10, 1);
            radio.paintIcon(item, g, 10, 12);
            System.out.println((img.getRGB(13, 7) == Color.RED.getRGB()) + "/"
                    + (img.getRGB(14, 16) == Color.RED.getRGB()) + "/" + (g.getColor() == Color.RED));
        }
        for (Icon empty : new Icon[]{BasicIconFactory.createEmptyFrameIcon(),
                BasicIconFactory.getCheckBoxIcon(), BasicIconFactory.getRadioButtonIcon(),
                BasicIconFactory.getMenuItemCheckIcon(), BasicIconFactory.getMenuItemArrowIcon()}) {
            empty.paintIcon(null, null, 0, 0);
        }
        g.dispose();
    }
}
