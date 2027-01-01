import javax.swing.*;
import javax.swing.plaf.basic.BasicTreeUI;
import javax.swing.tree.*;
import java.awt.*;
import java.awt.image.BufferedImage;

public class SwingTreeUIAppearance extends BasicTreeUI {
    public static void main(String[] args) {
        SwingTreeUIAppearance ui = new SwingTreeUIAppearance();
        JTree tree = new JTree(new String[]{"first","second"});
        tree.setUI(ui);
        ui.setPreferredMinSize(new Dimension(3000,2500));
        Dimension copy = ui.getPreferredMinSize();
        copy.width = 0;
        System.out.println(ui.getPreferredSize(tree).width+"/"+ui.getMinimumSize(tree).height+"/"+ui.getMaximumSize(tree).width);
        ui.setHashColor(Color.red);
        System.out.println((ui.getHashColor()==Color.red)+"/"+ui.getVerticalLegBuffer()+"/"+ui.getHorizontalLegBuffer());
        System.out.println(ui.createDefaultCellRenderer() instanceof DefaultTreeCellRenderer);
        System.out.println(ui.createDefaultCellEditor() instanceof DefaultTreeCellEditor);
        System.out.println(ui.getBaselineResizeBehavior(tree)==Component.BaselineResizeBehavior.CONSTANT_ASCENT);
        BufferedImage image = new BufferedImage(10,10,BufferedImage.TYPE_INT_RGB);
        Graphics g = image.getGraphics();
        g.setColor(Color.red);
        ui.drawDashedVerticalLine(g,2,1,8);
        ui.drawDashedHorizontalLine(g,6,1,8);
        ui.drawDashedHorizontalLine(g,3,8,2);
        for (int i=0;i<8;i++) System.out.print(image.getRGB(2,i)==Color.red.getRGB()?1:0);
        System.out.println();
        for (int i=0;i<8;i++) System.out.print(image.getRGB(i,6)==Color.red.getRGB()?1:0);
        System.out.println();
        g.dispose();
    }
}
