import java.awt.*;
import javax.swing.*;
import javax.swing.tree.*;

public class SwingTreeWidgetRenderer extends DefaultTreeCellRenderer {
    static class Tree extends JTree {
        public String convertValueToText(Object v, boolean sel, boolean open, boolean leaf, int row, boolean focus) {
            return "row" + row + "/" + v + "/" + sel + "/" + open + "/" + leaf + "/" + focus;
        }
    }
    static class Picture implements Icon {
        public int getIconWidth() { return 8; }
        public int getIconHeight() { return 9; }
        public void paintIcon(Component c, Graphics g, int x, int y) {}
    }
    public static void main(String[] args) {
        Tree tree = new Tree();
        System.out.println(tree.getCellRenderer() instanceof DefaultTreeCellRenderer);
        SwingTreeWidgetRenderer label = new SwingTreeWidgetRenderer();
        tree.setCellRenderer(label);
        Icon leaf = new Picture(), open = new Picture(), closed = new Picture();
        label.setLeafIcon(leaf);
        label.setOpenIcon(open);
        label.setClosedIcon(closed);
        label.setTextSelectionColor(Color.blue);
        label.setTextNonSelectionColor(Color.red);
        label.setBackgroundSelectionColor(Color.orange);
        label.setBorderSelectionColor(Color.gray);
        System.out.println((label.getBackgroundSelectionColor() == Color.orange) + "/" + (label.getBorderSelectionColor() == Color.gray));
        for (int i = 0; i < 3; ++i) {
            Component result = tree.getCellRenderer().getTreeCellRendererComponent(tree, "item", i == 1, i > 0, i == 2, i, i == 0);
            System.out.println((result == label) + "/" + label.getText() + "/" + label.hasFocus + "/" + label.selected);
            System.out.println((label.getIcon() == leaf) + "/" + (label.getIcon() == open) + "/" + (label.getIcon() == closed) + "/" + (label.getForeground() == Color.red));
        }
    }
}
