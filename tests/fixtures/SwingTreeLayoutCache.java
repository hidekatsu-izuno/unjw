import java.awt.Rectangle;
import java.util.Arrays;
import java.util.Enumeration;
import javax.swing.event.TreeModelEvent;
import javax.swing.tree.*;

public class SwingTreeLayoutCache {
    static class Dimensions extends AbstractLayoutCache.NodeDimensions {
        int extra;
        public Rectangle getNodeDimensions(Object node, int row, int depth, boolean open, Rectangle buffer) {
            Rectangle r = buffer == null ? new Rectangle() : buffer;
            r.setBounds(7 * depth, -200, node.toString().length() * 5 + (open ? 3 : 0), 9 + depth + extra);
            return r;
        }
    }
    static void measure(AbstractLayoutCache layout, TreePath first) {
        System.out.println(layout.getRowCount() + "/" + layout.getPreferredHeight() + "/" + layout.getPreferredWidth(null));
        Rectangle rect = new Rectangle();
        for (int i = 0; i < layout.getRowCount(); i++) {
            TreePath path = layout.getPathForRow(i);
            boolean reuse = layout.getBounds(path, rect) == rect;
            System.out.println(path.getLastPathComponent() + ":" + layout.getRowForPath(path) + "/" + reuse +
                "/" + rect.x + "/" + rect.y + "/" + rect.width + "/" + rect.height);
        }
        for (int y : new int[]{-1, 2, 16, 100}) {
            TreePath path = layout.getPathClosestTo(-5, y);
            System.out.println(path.getLastPathComponent());
        }
        System.out.println(layout.getPreferredWidth(new Rectangle(0, 0, 20, 7)));
        Enumeration<TreePath> paths = layout.getVisiblePathsFrom(first);
        while (paths.hasMoreElements()) System.out.print(paths.nextElement().getLastPathComponent() + "/");
        System.out.println();
    }
    static void test(AbstractLayoutCache cache) {
        DefaultMutableTreeNode root = new DefaultMutableTreeNode("root");
        DefaultMutableTreeNode a = new DefaultMutableTreeNode("a");
        DefaultMutableTreeNode b = new DefaultMutableTreeNode("b");
        DefaultMutableTreeNode c = new DefaultMutableTreeNode("child");
        root.add(a);
        root.add(b);
        a.add(c);
        TreePath top = new TreePath(root);
        TreePath first = top.pathByAddingChild(a);
        TreePath deep = first.pathByAddingChild(c);
        DefaultTreeModel model = new DefaultTreeModel(root);
        DefaultTreeSelectionModel choice = new DefaultTreeSelectionModel();
        Dimensions sizes = new Dimensions();
        System.out.println(cache.getRowHeight() + "/" + cache.isRootVisible() + "/" + cache.getRowCount());
        cache.setNodeDimensions(sizes);
        cache.setSelectionModel(choice);
        cache.setModel(model);
        System.out.println((choice.getRowMapper() == cache) + "/" + cache.isExpanded(top) + "/" + cache.getRowCount());
        if (cache instanceof FixedHeightLayoutCache) {
            try { cache.setRowHeight(0); }
            catch (IllegalArgumentException e) { System.out.println("invalid"); }
            cache.setRowHeight(13);
        }
        cache.setRootVisible(true);
        cache.setExpandedState(first, true);
        measure(cache, first);
        System.out.println(cache.getVisibleChildCount(top) + "/" + cache.getExpandedState(first));
        choice.setSelectionPath(deep);
        System.out.println(choice.getMinSelectionRow());
        cache.setExpandedState(first, false);
        System.out.println(Arrays.toString(cache.getRowsForPaths(new TreePath[]{top, first, deep})));
        cache.setRootVisible(false);
        cache.setExpandedState(deep, true);
        measure(cache, first);
        sizes.extra = 2;
        cache.invalidateSizes();
        cache.invalidatePathBounds(first);
        System.out.println(cache.getPreferredHeight());
        DefaultMutableTreeNode item = new DefaultMutableTreeNode("item");
        a.insert(item, 0);
        TreeModelEvent event = new TreeModelEvent(model, first, new int[]{0}, new Object[]{item});
        cache.treeNodesInserted(event);
        System.out.println(cache.getRowCount() + "/" + cache.getRowForPath(deep));
        a.remove(0);
        cache.treeNodesRemoved(event);
        System.out.println(cache.getRowCount() + "/" + cache.getRowForPath(deep));
        cache.treeStructureChanged(new TreeModelEvent(model, top));
        cache.setSelectionModel(null);
        System.out.println(cache.getRowCount() + "/" + (choice.getRowMapper() == null));
        cache.setModel(null);
        System.out.println(cache.getPathClosestTo(0, 0) == null);
    }
    public static void main(String[] args) {
        test(new FixedHeightLayoutCache());
        test(new VariableHeightLayoutCache());
    }
}
