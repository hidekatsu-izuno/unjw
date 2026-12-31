import javax.swing.event.TableModelListener;
import javax.swing.table.DefaultTableModel;
import javax.swing.table.TableModel;
import javax.swing.tree.DefaultMutableTreeNode;
import javax.swing.tree.DefaultTreeModel;
import javax.swing.tree.TreeModel;

public class SwingTableTree {
    private static void print(TableModel model) {
        for (int row = 0; row < model.getRowCount(); row++) {
            for (int column = 0; column < model.getColumnCount(); column++) {
                System.out.print(" " + model.getValueAt(row, column));
            }
            System.out.println();
        }
    }

    public static void main(String[] args) {
        DefaultTableModel table = new DefaultTableModel(0, 2);
        TableModelListener listener = event -> System.out.println(
            (event.getSource() == table) + " " + event.getType() + " " +
            event.getFirstRow() + " " + event.getLastRow() + " " + event.getColumn());
        table.addTableModelListener(listener);
        table.addRow(new String[]{"A", "a"});
        table.addRow(new Object[]{"C"});
        table.insertRow(1, new Object[]{"B", "b", "extra"});
        table.addRow((Object[]) null);
        table.setValueAt("D", 3, 0);
        table.moveRow(1, 2, 0);
        print(table);
        table.moveRow(0, 1, 2);
        table.removeRow(1);
        table.setRowCount(3);
        table.setRowCount(4);
        table.setColumnCount(3);
        print(table);
        table.setRowCount(2);
        table.setColumnCount(1);
        table.removeTableModelListener(listener);
        table.setValueAt("changed", 0, 0);
        print(table);
        try {
            table.getValueAt(0, 1);
        } catch (ArrayIndexOutOfBoundsException expected) {
            System.out.println("invalid column");
        }
        DefaultMutableTreeNode root = new DefaultMutableTreeNode("root");
        DefaultMutableTreeNode first = new DefaultMutableTreeNode("first");
        DefaultMutableTreeNode last = new DefaultMutableTreeNode("last");
        DefaultTreeModel model = new DefaultTreeModel(root);
        TreeModel tree = model;
        root.add(first);
        root.add(last);
        root.add(first);
        System.out.println(tree.getRoot() + " " + tree.getChild(root, 0) + " " +
            tree.getIndexOfChild(root, first));
        model.insertNodeInto(first, last, 0);
        System.out.println(tree.getChildCount(root) + " " + first.getParent());
        try {
            first.add(root);
        } catch (IllegalArgumentException expected) {
            System.out.println("cycle");
        }
        model.removeNodeFromParent(first);
        System.out.println(first.isRoot() + " " + tree.isLeaf(last));
        model.setAsksAllowsChildren(true);
        System.out.println(tree.isLeaf(last));
        last.setAllowsChildren(false);
        try {
            last.add(first);
        } catch (IllegalStateException expected) {
            System.out.println("leaf");
        }
        root.removeAllChildren();
        System.out.println(last.getParent() + " " + root.isLeaf());
    }
}
