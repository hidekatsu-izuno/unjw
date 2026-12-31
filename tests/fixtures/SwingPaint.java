import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.border.LineBorder;
import javax.swing.plaf.PanelUI;

public class SwingPaint {
    static class Trace extends JPanel {
        final String id;
        Trace(String name, Color color) {
            super(null);
            id = name;
            setBackground(color);
            setForeground(Color.BLACK);
            setFont(new Font("Dialog", Font.PLAIN, 12));
            setUI(new PanelUI() {
                public void paint(Graphics g, JComponent c) {
                    System.out.println(id + ".ui");
                    g.setColor(Color.WHITE);
                    g.fillRect(2, 2, 1, 1);
                }
            });
        }
        protected void paintComponent(Graphics g) {
            System.out.println(id + ".body/" + isPaintingForPrint());
            super.paintComponent(g);
        }
        protected void paintBorder(Graphics g) {
            System.out.println(id + ".border");
            super.paintBorder(g);
        }
        protected void paintChildren(Graphics g) {
            System.out.println(id + ".children");
            super.paintChildren(g);
        }
        protected void printComponent(Graphics g) {
            System.out.println(id + ".print");
            super.printComponent(g);
        }
    }

    public static void main(String[] args) {
        Trace root = new Trace("root", Color.RED);
        root.setSize(20, 15);
        root.setBorder(new LineBorder(Color.BLUE));
        Trace child = new Trace("child", Color.GREEN);
        child.setBounds(5, 6, 8, 5);
        root.add(child);
        BufferedImage out = new BufferedImage(20, 15, BufferedImage.TYPE_INT_ARGB);
        Graphics g = out.getGraphics();
        root.paint(g);
        for (int[] xy : new int[][]{{0,0},{1,1},{2,2},{5,6},{7,8},{13,11}}) {
            System.out.println(Integer.toHexString(out.getRGB(xy[0], xy[1])));
        }
        g.setClip(0, 0, 4, 4);
        root.printAll(g);
        System.out.println(root.isPaintingForPrint());
        g.dispose();
    }
}
