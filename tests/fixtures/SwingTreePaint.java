import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.BasicTreeUI;
import javax.swing.tree.*;

public class SwingTreePaint {
    static class Cell extends JComponent implements TreeCellRenderer {
        int row;
        boolean selected;
        public Component getTreeCellRendererComponent(JTree tree, Object value, boolean sel,
                boolean expanded, boolean leaf, int index, boolean focus) {
            row = index;
            selected = sel;
            return this;
        }
        public Dimension getPreferredSize() { return new Dimension(42, 16); }
        public void paint(Graphics g) {
            System.out.println("paint/" + row + "/" + getWidth() + "/" + getHeight());
            g.setColor(selected ? Color.green : Color.blue);
            g.fillRect(0, 0, getWidth(), getHeight());
        }
    }
    static class Probe extends BasicTreeUI {
        protected void paintRow(Graphics g, Rectangle clip, Insets insets, Rectangle bounds,
                TreePath path, int row, boolean expanded, boolean opened, boolean leaf) {
            System.out.println(path + "/" + row + "/" + expanded + "/" + opened + "/" + leaf);
            super.paintRow(g, clip, insets, bounds, path, row, expanded, opened, leaf);
        }
    }
    static void draw(JTree tree, int y, int h) {
        BufferedImage image = new BufferedImage(110, 64, BufferedImage.TYPE_INT_RGB);
        Graphics g = image.getGraphics();
        g.setClip(0, y, 110, h);
        tree.getUI().paint(g, tree);
        g.dispose();
        System.out.println(image.getRGB(30, 8) + "/" + image.getRGB(30, 24) + "/"
                + image.getRGB(30, 40) + "/" + image.getRGB(30, 56));
    }
    public static void main(String[] args) throws Exception {
        JTree tree = new JTree();
        tree.setSize(110, 64);
        tree.setCellRenderer(new Cell());
        tree.setRowHeight(16);
        tree.setSelectionRow(2);
        draw(tree, 0, 64);
        tree.setUI(new Probe());
        Dimension size = tree.getUI().getPreferredSize(tree);
        System.out.println(size.width + "/" + size.height);
        draw(tree, 17, 30);
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        tree.updateUI();
        draw(tree, 0, 64);
    }
}
