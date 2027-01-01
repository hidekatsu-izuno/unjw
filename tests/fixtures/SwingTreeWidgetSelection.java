import java.util.Arrays;
import javax.swing.*;
import javax.swing.event.*;
import javax.swing.tree.*;

public class SwingTreeWidgetSelection implements TreeSelectionListener {
    public void valueChanged(TreeSelectionEvent e) {
        System.out.println("selection/" + (e.getSource() instanceof JTree) + "/" + e.getPaths().length);
    }
    static void show(JTree t) {
        System.out.println(Arrays.toString(t.getSelectionRows()) + "/" + t.getMinSelectionRow()
            + "/" + t.getMaxSelectionRow() + "/" + t.getSelectionCount() + "/" + t.getLastSelectedPathComponent());
        System.out.println(t.getLeadSelectionRow() + "/" + t.isRowSelected(1) + "/" + t.isSelectionEmpty());
    }
    // DefaultMutableTreeNode has an identity hash. The JDK enumerates a
    // Hashtable after removal, so only the order of its survivors can vary.
    static void showSurvivors(JTree t, boolean fixed) {
        if (fixed) {
            show(t);
            return;
        }
        int[] rows = t.getSelectionRows();
        Arrays.sort(rows);
        String[] names = new String[rows.length];
        for (int i = 0; i < rows.length; ++i) {
            names[i] = t.getPathForRow(rows[i]).getLastPathComponent().toString();
        }
        System.out.println(Arrays.toString(rows) + "/" + Arrays.toString(names)
            + "/" + t.getMinSelectionRow() + "/" + t.getMaxSelectionRow()
            + "/" + t.getSelectionCount() + "/" + t.isRowSelected(1) + "/" + t.isSelectionEmpty());
        System.out.println(t.isRowSelected(t.getLeadSelectionRow())
            + "/" + t.isPathSelected(t.getLeadSelectionPath())
            + "/" + t.getSelectionPath().getLastPathComponent().equals(t.getLastSelectedPathComponent()));
    }
    static class Node extends DefaultMutableTreeNode {
        final int hash;
        Node(String label, int hash) { super(label); this.hash = hash; }
        public int hashCode() { return hash; }
    }
    public static void main(String[] args) {
        exercise(new JTree(), false);
        Node root = new Node("JTree", 0);
        Node colors = new Node("colors", 1);
        for (String color : new String[]{"blue", "violet", "red", "yellow"}) {
            colors.add(new Node(color, color.hashCode()));
        }
        root.add(colors);
        root.add(new Node("sports", 2));
        root.add(new Node("food", 3));
        exercise(new JTree(root), true);
    }
    static void exercise(JTree tree, boolean fixed) {
        SwingTreeWidgetSelection listener = new SwingTreeWidgetSelection();
        tree.addTreeSelectionListener(listener);
        System.out.println(tree.getSelectionPaths() == null);
        tree.setSelectionRow(1);
        show(tree);
        tree.addSelectionRows(new int[]{2, 3});
        show(tree);
        tree.removeSelectionRow(2);
        showSurvivors(tree, fixed);
        tree.expandRow(1);
        showSurvivors(tree, fixed);
        TreePath blue = tree.getPathForRow(2);
        tree.setSelectionPath(blue);
        show(tree);
        tree.collapseRow(1);
        show(tree);
        tree.setSelectionPath(blue);
        show(tree);
        tree.setSelectionInterval(3, -1);
        show(tree);
        tree.removeSelectionInterval(1, 2);
        showSurvivors(tree, fixed);
        tree.removeTreeSelectionListener(listener);
        tree.clearSelection();
        show(tree);
        if (fixed) {
            tree.collapseRow(1);
            tree.setSelectionRow(1);
            tree.addSelectionRows(new int[]{2, 1, 3, 3});
            show(tree);
        }
    }
}
