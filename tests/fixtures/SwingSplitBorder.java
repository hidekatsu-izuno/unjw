import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.BasicBorders;
public class SwingSplitBorder {
    public static void main(String[] args) throws Exception {
        JSplitPane p = new JSplitPane(JSplitPane.HORIZONTAL_SPLIT,new JPanel(),new JPanel());
        p.setSize(68,48);
        p.setBackground(Color.green);
        System.out.println(p.getBorder().getClass().getName());
        BasicBorders.SplitPaneBorder border = new BasicBorders.SplitPaneBorder(Color.red,Color.blue);
        for (int axis : new int[]{1,0}) {
            p.setOrientation(axis);
            p.setDividerLocation(19);
            p.doLayout();
            BufferedImage canvas = new BufferedImage(70,50,BufferedImage.TYPE_INT_ARGB);
            Graphics g = canvas.getGraphics();
            border.paintBorder(p,g,0,0,68,48);
            g.dispose();
            int hash = 0;
            for (int y=0; y<50; y++)
                for (int x=0; x<70; x++)
                    hash = 31 * hash + canvas.getRGB(x,y);
            System.out.println(hash);
        }
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        p.updateUI();
        System.out.println(p.getUI().getClass().getName() + "/" + p.getComponentCount());
    }
}
