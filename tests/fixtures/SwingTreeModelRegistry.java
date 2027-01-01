import javax.swing.event.*;
import javax.swing.tree.*;

public class SwingTreeModelRegistry extends DefaultTreeModel implements TreeModelListener {
    SwingTreeModelRegistry(TreeNode root) { super(root); }
    public void treeStructureChanged(TreeModelEvent e) { System.out.println(e.getTreePath()); }
    public void treeNodesChanged(TreeModelEvent e) { System.out.println(e.getTreePath()); }
    public void treeNodesInserted(TreeModelEvent e) { System.out.println(e.getTreePath()); }
    public void treeNodesRemoved(TreeModelEvent e) { System.out.println(e.getTreePath()); }
    public static void main(String[] args) {
        DefaultMutableTreeNode root = new DefaultMutableTreeNode("root");
        SwingTreeModelRegistry model = new SwingTreeModelRegistry(root);
        model.addTreeModelListener(model);
        System.out.println(model.listenerList.getListenerCount(TreeModelListener.class));
        model.listenerList.add(TreeModelListener.class,model);
        System.out.println(model.getTreeModelListeners().length);
        model.insertNodeInto(new DefaultMutableTreeNode("child"),root,0);
        model.removeTreeModelListener(model);
        model.reload();
        model.listenerList.remove(TreeModelListener.class,model);
        System.out.println(model.getListeners(TreeModelListener.class).length);
        model.reload();
    }
}
