import java.util.Hashtable;
import java.util.Vector;
import javax.swing.JTree;
import javax.swing.tree.DefaultMutableTreeNode;

public class SwingTreeWidgetDynamic {
    static void show(JTree tree) {
        System.out.println(tree.isRootVisible() + "/" + tree.getShowsRootHandles()
                + "/" + tree.getRowCount() + "/" + tree.getModel().getRoot());
    }

    public static void main(String[] args) {
        Vector<String> values = new Vector<>();
        values.add("first");
        JTree.DynamicUtilTreeNode node = new JTree.DynamicUtilTreeNode("node", values);
        values.add("second");
        System.out.println(node.isLeaf() + "/" + node.getChildAt(1));
        values.add("third");
        System.out.println(node.children().nextElement() + "/" + node.getChildCount());
        JTree.DynamicUtilTreeNode empty = new JTree.DynamicUtilTreeNode("empty", new Object[0]);
        System.out.println(empty.isLeaf() + "/" + empty.getChildCount());

        JTree array = new JTree(new Object[] { "single", new String[] { "one", "two" } });
        show(array);
        array.expandRow(1);
        System.out.println(array.getRowCount() + "/" + array.getPathForRow(3).getLastPathComponent());
        show(new JTree(values));
        Hashtable<String,Object> map = new Hashtable<>();
        map.put("key", values);
        JTree table = new JTree(map);
        show(table);
        table.expandRow(0);
        System.out.println(table.getRowCount() + "/" + table.getPathForRow(3));
        DefaultMutableTreeNode root = new DefaultMutableTreeNode("parent");
        JTree.DynamicUtilTreeNode.createChildren(root, new String[] {"child"});
        System.out.println(root.getChildAt(0) + "/" + root.getChildAt(0).isLeaf());
    }
}
