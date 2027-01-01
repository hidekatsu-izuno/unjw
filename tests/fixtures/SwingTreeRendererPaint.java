import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.*;
import javax.swing.tree.*;

public class SwingTreeRendererPaint {
    public static void main(String[] args) {
        JTree tree = new JTree();
        Font font = new Font("Dialog", Font.PLAIN, 16);
        tree.setFont(font);
        DefaultTreeCellRenderer r = new DefaultTreeCellRenderer();
        r.setFont(new FontUIResource(font));
        r.setBackground(new ColorUIResource(Color.cyan));
        r.setLeafIcon(null);
        r.setBackgroundSelectionColor(Color.yellow);
        r.setBackgroundNonSelectionColor(Color.white);
        r.setBorderSelectionColor(Color.red);
        r.setSize(50,18);
        r.setPreferredSize(new Dimension(82,24));
        r.addPropertyChangeListener(e -> System.out.println(e.getPropertyName()));
        BufferedImage image = new BufferedImage(50,18,BufferedImage.TYPE_INT_RGB);
        Graphics g = image.getGraphics();
        r.getTreeCellRendererComponent(tree,"x",true,false,true,1,true);
        System.out.println((r.getFont()==font)+"/"+(r.getBackground()==null)+"/"+r.getPreferredSize().width);
        r.paint(g);
        System.out.println((image.getRGB(0,0)==Color.red.getRGB())+"/"+(image.getRGB(43,8)==Color.yellow.getRGB()));
        r.getTreeCellRendererComponent(tree,"y",false,false,true,1,false);
        r.paint(g);
        System.out.println(image.getRGB(43,8)==Color.white.getRGB());
        g.dispose();
    }
}
