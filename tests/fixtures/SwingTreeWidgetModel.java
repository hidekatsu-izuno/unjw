import java.util.Arrays;
import java.util.Enumeration;
import javax.swing.*;
import javax.swing.event.*;
import javax.swing.tree.*;

public class SwingTreeWidgetModel extends JTree implements TreeSelectionListener {
    int changes;

    SwingTreeWidgetModel(TreeModel model) {
        super(model);
        addTreeSelectionListener(this);
    }
    public void valueChanged(TreeSelectionEvent e) { changes++; }

    void report() {
        System.out.println(getRowCount() + "/" + Arrays.toString(getSelectionRows()) + "/" + getSelectionCount()
            + "/" + getLastSelectedPathComponent() + "/" + changes);
        changes = 0;
    }

    static int count(Enumeration<TreePath> e) {
        if (e == null) return -1;
        int n = 0;
        while (e.hasMoreElements()) { e.nextElement(); n++; }
        return n;
    }

    void inspect(TreePath root) {
        System.out.println(count(getDescendantToggledPaths(root)) + "/" + count(getExpandedDescendants(root)));
    }

    static DefaultMutableTreeNode child(DefaultMutableTreeNode parent, String value) {
        DefaultMutableTreeNode node = new DefaultMutableTreeNode(value);
        parent.add(node);
        return node;
    }

    public static void main(String[] args) {
        DefaultMutableTreeNode root = new DefaultMutableTreeNode("r");
        DefaultMutableTreeNode a = child(root,"a");
        DefaultMutableTreeNode b = child(root,"b");
        DefaultMutableTreeNode c = child(root,"c");
        child(a,"a0"); child(a,"a1"); child(b,"b0"); child(c,"c0");
        DefaultTreeModel model = new DefaultTreeModel(root);
        SwingTreeWidgetModel tree = new SwingTreeWidgetModel(model);
        TreePath rootPath = tree.getPathForRow(0);
        TreePath aPath = tree.getPathForRow(1);
        TreePath bPath = tree.getPathForRow(2);
        TreePath cPath = tree.getPathForRow(3);
        tree.expandPath(aPath); tree.expandPath(bPath); tree.expandPath(cPath);
        tree.inspect(rootPath);
        tree.setSelectionRows(new int[]{2,5,7});
        tree.report();
        DefaultMutableTreeNode added = new DefaultMutableTreeNode("extra");
        model.insertNodeInto(added,root,0);
        tree.report();
        model.removeNodeFromParent(added);
        tree.report();
        root.remove(1); root.remove(0);
        model.nodesWereRemoved(root, new int[]{0,1}, new Object[]{a,b});
        tree.report();
        tree.inspect(rootPath);
        System.out.println(tree.hasBeenExpanded(aPath) + "/" + tree.hasBeenExpanded(bPath) + "/" + tree.isExpanded(cPath));
        model.reload(c);
        tree.report();
        tree.inspect(rootPath);
        tree.setSelectionPath(cPath);
        model.reload();
        tree.report();
        tree.inspect(rootPath);
        model.removeNodeFromParent(c);
        tree.report();
        tree.inspect(rootPath);
    }
}
