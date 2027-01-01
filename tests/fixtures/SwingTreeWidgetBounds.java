import java.awt.*;
import javax.swing.*;
import javax.swing.tree.*;

public class SwingTreeWidgetBounds extends JLabel implements TreeCellRenderer {
    int row;
    public Component getTreeCellRendererComponent(JTree tree, Object value, boolean selected, boolean expanded, boolean leaf, int index, boolean focus) {
        row = index;
        return this;
    }
    public Dimension getPreferredSize() { return new Dimension(42, 11 + row); }
    static void inspect(JTree tree) {
        System.out.println(tree.isFixedRowHeight() + "/" + tree.getRowHeight() + "/" + tree.getRowBounds(-1));
        for (int i = 0; i < tree.getRowCount(); i++) {
            Rectangle b = tree.getRowBounds(i);
            System.out.println(b.x + "/" + b.y + "/" + b.width + "/" + b.height);
            System.out.println(tree.getRowForLocation(b.x, b.y) + "/" + tree.getRowForLocation(b.x - 1, b.y)
                + "/" + tree.getClosestRowForLocation(b.x + 200, b.y));
        }
        System.out.println(tree.getClosestRowForLocation(-10,-10) + "/" + tree.getClosestRowForLocation(500,500));
    }
    public static void main(String[] args) {
        JTree tree = new JTree();
        tree.setSize(160, 100);
        tree.setCellRenderer(new SwingTreeWidgetBounds());
        tree.setRowHeight(18);
        inspect(tree);
        tree.setRootVisible(false);
        tree.setShowsRootHandles(true);
        tree.setRowHeight(0);
        inspect(tree);
        tree.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        inspect(tree);
    }
}
