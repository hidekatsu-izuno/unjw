import java.util.Arrays;
import java.util.Enumeration;
import java.util.NoSuchElementException;
import javax.swing.tree.*;

public class SwingTreeNavigation extends DefaultMutableTreeNode {
    SwingTreeNavigation(String value) { super(value); }
    static class Model extends DefaultTreeModel {
        Model(TreeNode root) { super(root); }
        TreeNode[] path(TreeNode n) { return getPathToRoot(n, 2); }
    }
    static void show(Enumeration<?> nodes) {
        StringBuilder order = new StringBuilder();
        while (nodes.hasMoreElements()) order.append(nodes.nextElement());
        System.out.println(order);
    }
    public static void main(String[] args) {
        SwingTreeNavigation r = new SwingTreeNavigation("R");
        SwingTreeNavigation a = new SwingTreeNavigation("A");
        SwingTreeNavigation b = new SwingTreeNavigation("B");
        SwingTreeNavigation c = new SwingTreeNavigation("C");
        SwingTreeNavigation d = new SwingTreeNavigation("D");
        SwingTreeNavigation e = new SwingTreeNavigation("E");
        r.add(a); r.add(b); a.add(c); a.add(d); b.add(e);
        System.out.println(EMPTY_ENUMERATION.hasMoreElements());
        System.out.println(r.getRoot()+"/"+c.getRoot()+"/"+r.getDepth()+"/"+c.getLevel()+"/"+a.getLeafCount());
        System.out.println(a.isNodeChild(c)+"/"+c.isNodeSibling(d)+"/"+c.isNodeSibling(e)+"/"+r.isNodeDescendant(d)+"/"+r.isNodeRelated(new SwingTreeNavigation("X")));
        System.out.println(c.getSharedAncestor(e)+"/"+e.getSharedAncestor(b)+"/"+d.getSharedAncestor(c));
        System.out.println(a.getFirstChild()+"/"+a.getLastChild()+"/"+r.getChildAfter(a)+"/"+r.getChildBefore(b)+"/"+a.getSiblingCount());
        System.out.println(r.getFirstLeaf()+"/"+r.getLastLeaf()+"/"+e.getPreviousLeaf()+"/"+d.getNextLeaf());
        System.out.println(b.getPreviousNode()+"/"+b.getNextNode()+"/"+d.getNextNode()+"/"+a.getPreviousNode()+"/"+e.getNextNode());
        System.out.println(a.getNextSibling()+"/"+b.getPreviousSibling()+"/"+r.getPreviousSibling());
        System.out.println(Arrays.toString(c.getPath())+"/"+Arrays.toString(c.getUserObjectPath()));
        System.out.println(Arrays.toString(c.getPathToRoot(c,1))+"/"+Arrays.toString(new Model(a).path(c)));
        show(r.breadthFirstEnumeration());
        show(r.preorderEnumeration());
        show(r.depthFirstEnumeration());
        show(r.postorderEnumeration());
        show(e.pathFromAncestorEnumeration(r));
        try { c.pathFromAncestorEnumeration(b); } catch (IllegalArgumentException x) { System.out.println(x.getMessage()); }
        try { d.getFirstChild(); } catch (NoSuchElementException x) { System.out.println(x.getMessage()); }
        try { r.getChildBefore(c); } catch (IllegalArgumentException x) { System.out.println(x.getMessage()); }
        SwingTreeNavigation clone = (SwingTreeNavigation)a.clone();
        System.out.println(clone.getParent()+"/"+clone.getChildCount()+"/"+clone.getUserObject());
        clone.add(new SwingTreeNavigation("new"));
        System.out.println(clone.getChildCount()+"/"+a.getChildCount());
    }
}
