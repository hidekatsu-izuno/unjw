import java.awt.Point;
import javax.accessibility.*;
import javax.swing.*;
import javax.swing.tree.*;

public class SwingTreeAccessible {
    public static void main(String[] args) {
        DefaultMutableTreeNode root = new DefaultMutableTreeNode("root");
        root.add(new DefaultMutableTreeNode("first"));
        root.add(new DefaultMutableTreeNode("second"));
        JTree t = new JTree(root);
        t.setSize(240,100);
        t.setRowHeight(20);
        AccessibleContext ctx = t.getAccessibleContext();
        System.out.println((ctx.getAccessibleRole() == AccessibleRole.TREE) + "/" + ctx.getAccessibleChildrenCount());
        Accessible node = ctx.getAccessibleChild(0);
        AccessibleContext parent = node.getAccessibleContext();
        AccessibleContext child = parent.getAccessibleChild(1).getAccessibleContext();
        System.out.println(parent.getAccessibleName()+"/"+parent.getAccessibleIndexInParent()+"/"+parent.getAccessibleChildrenCount());
        System.out.println(child.getAccessibleName()+"/"+child.getAccessibleIndexInParent()+"/"+(child.getAccessibleParent()==node));
        System.out.println(ctx.getAccessibleChild(1)==null && parent.getAccessibleChild(-1)==null);
        System.out.println(parent.getAccessibleComponent().getBounds().equals(t.getRowBounds(0)));
        System.out.println(ctx.getAccessibleComponent().getAccessibleAt(new Point(3, 44)).getAccessibleContext().getAccessibleName());
        System.out.println(parent.getAccessibleStateSet().contains(AccessibleState.EXPANDED));
        AccessibleSelection selection = parent.getAccessibleSelection();
        selection.addAccessibleSelection(1);
        System.out.println(selection.getAccessibleSelectionCount()+"/"+selection.getAccessibleSelection(0).getAccessibleContext().getAccessibleName());
        System.out.println(child.getAccessibleStateSet().contains(AccessibleState.SELECTED));
        selection.selectAllAccessibleSelection();
        System.out.println(selection.getAccessibleSelectionCount());
        selection.clearAccessibleSelection();
        System.out.println(t.getSelectionCount());
        AccessibleAction action = parent.getAccessibleAction();
        System.out.println(action.getAccessibleActionCount()+"/"+action.getAccessibleActionDescription(0));
        System.out.println(action.doAccessibleAction(0)+"/"+t.isCollapsed(0));
        System.out.println(action.doAccessibleAction(0)+"/"+t.isExpanded(0));
        System.out.println(child.getAccessibleAction().getAccessibleActionCount());
        t.setRootVisible(false);
        System.out.println(ctx.getAccessibleChildrenCount()+"/"+ctx.getAccessibleChild(0).getAccessibleContext().getAccessibleName());
    }
}
