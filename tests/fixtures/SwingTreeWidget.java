import javax.swing.*;
import javax.swing.event.*;
import javax.swing.tree.*;

public class SwingTreeWidget implements TreeExpansionListener, TreeWillExpandListener {
    public void treeExpanded(TreeExpansionEvent e) { log("open", e); }
    public void treeCollapsed(TreeExpansionEvent e) { log("close", e); }
    public void treeWillExpand(TreeExpansionEvent e) { log("opening", e); }
    public void treeWillCollapse(TreeExpansionEvent e) { log("closing", e); }
    void log(String event, TreeExpansionEvent e) {
        JTree t = (JTree)e.getSource();
        System.out.println(event + "/" + e.getPath().getLastPathComponent() + "/" + t.isExpanded(e.getPath()));
    }
    static void show(JTree t) {
        System.out.println(t.getRowCount() + "/" + t.getPathForRow(-1) + "/" + t.getPathForRow(t.getRowCount()));
        for (int i = 0; i < t.getRowCount(); i++) {
            TreePath p = t.getPathForRow(i);
            System.out.println(t.getRowForPath(p) + "/" + p.getLastPathComponent() + "/" + t.isCollapsed(i) + "/" + t.hasBeenExpanded(p));
        }
    }
    public static void main(String[] args) {
        JTree tree = new JTree();
        SwingTreeWidget monitor = new SwingTreeWidget();
        tree.addTreeExpansionListener(monitor);
        tree.addTreeWillExpandListener(monitor);
        show(tree);
        TreePath colors = tree.getPathForRow(1);
        tree.expandPath(colors);
        tree.expandRow(2);
        TreePath blue = tree.getPathForRow(2);
        show(tree);
        tree.collapseRow(1);
        System.out.println(tree.getRowForPath(blue) + "/" + tree.isVisible(blue) + "/" + tree.hasBeenExpanded(colors));
        tree.makeVisible(blue);
        tree.setRootVisible(false);
        show(tree);
        tree.removeTreeExpansionListener(monitor);
        tree.removeTreeWillExpandListener(monitor);
        tree.collapsePath(colors);
        show(tree);
        tree.setModel(new DefaultTreeModel(new DefaultMutableTreeNode("solo")));
        tree.setRootVisible(true);
        show(tree);
    }
}
