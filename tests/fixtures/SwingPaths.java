import javax.swing.event.*;
import javax.swing.tree.*;
import java.util.Arrays;

public class SwingPaths implements TreeModelListener {
    private final boolean mutate;
    SwingPaths(boolean mutate) { this.mutate = mutate; }
    private void log(String change, TreeModelEvent e) {
        Object[] children = e.getChildren();
        int[] indices = e.getChildIndices();
        if (mutate) {
            if (children != null && children.length > 0) children[0] = null;
            if (indices != null && indices.length > 0) indices[0] = 99;
        } else {
            System.out.println(change + " " + e.getTreePath() + " " +
                Arrays.toString(e.getPath()) + " " + Arrays.toString(children) +
                " " + Arrays.toString(indices));
        }
    }
    public void treeNodesInserted(TreeModelEvent e) { log("insert", e); }
    public void treeNodesRemoved(TreeModelEvent e) { log("remove", e); }
    public void treeNodesChanged(TreeModelEvent e) { log("change", e); }
    public void treeStructureChanged(TreeModelEvent e) { log("reload", e); }
    public static void main(String[] args) {
        String[] input = {"a", "b", "c"};
        TreePath p = new TreePath(input);
        input[1] = "modified";
        TreePath q = new TreePath("a").pathByAddingChild("b");
        System.out.println(p + " " + q + " " + q.isDescendant(p) + " " +
            p.isDescendant(q) + " " + q.equals(p.getParentPath()));
        System.out.println(p.getPathCount() + " " + p.getPathComponent(1) + " " +
            p.getLastPathComponent() + " " + p.hashCode());
        try { new TreePath(new Object[]{"a", null, "b"}); }
        catch (IllegalArgumentException e) { System.out.println("null"); }
        try { p.getPathComponent(3); }
        catch (IllegalArgumentException e) { System.out.println("bounds"); }
        DefaultMutableTreeNode root = new DefaultMutableTreeNode("root");
        DefaultMutableTreeNode parent = new DefaultMutableTreeNode("parent");
        DefaultMutableTreeNode item = new DefaultMutableTreeNode("child");
        DefaultTreeModel model = new DefaultTreeModel(root);
        SwingPaths log = new SwingPaths(false);
        model.addTreeModelListener(log);
        model.addTreeModelListener(new SwingPaths(true));
        model.insertNodeInto(parent, root, 0);
        model.insertNodeInto(item, parent, 0);
        TreePath path = new TreePath(model.getPathToRoot(item));
        model.valueForPathChanged(path, "edited");
        model.nodeChanged(root);
        model.reload(parent);
        model.removeNodeFromParent(item);
        model.reload();
        model.setRoot(null);
        model.setRoot(parent);
        model.removeTreeModelListener(log);
        model.nodeChanged(parent);
        System.out.println(model.getTreeModelListeners().length);
    }
}
