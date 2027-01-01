import javax.swing.*;
import javax.swing.tree.*;
import javax.swing.event.*;

public class SwingTreeWidgetVeto implements TreeWillExpandListener {
    boolean veto;
    public void treeWillExpand(TreeExpansionEvent e) throws ExpandVetoException {
        if (veto) throw new ExpandVetoException(e, "denied");
    }
    public void treeWillCollapse(TreeExpansionEvent e) throws ExpandVetoException {
        if (veto) throw new ExpandVetoException(e);
    }
    public static void main(String[] args) {
        JTree t = new JTree();
        TreePath path = t.getPathForRow(1);
        SwingTreeWidgetVeto listener = new SwingTreeWidgetVeto();
        t.addTreeWillExpandListener(listener);
        listener.veto = true;
        t.expandPath(path);
        System.out.println(t.isExpanded(path) + "/" + t.hasBeenExpanded(path));
        try {
            t.fireTreeWillExpand(path);
        } catch (ExpandVetoException ex) {
            System.out.println(ex.getMessage());
        }
        listener.veto = false;
        t.expandPath(path);
        listener.veto = true;
        t.collapsePath(path);
        System.out.println(t.isExpanded(path) + "/" + t.getRowCount());
        t.removeTreeWillExpandListener(listener);
        t.collapsePath(path);
        System.out.println(t.isExpanded(path) + "/" + t.getRowCount());
    }
}
