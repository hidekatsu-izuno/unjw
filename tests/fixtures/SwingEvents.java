import javax.swing.event.*;
import javax.swing.tree.TreePath;
import javax.swing.JLabel;

public class SwingEvents {
    public static void main(String[] args) {
        JLabel label = new JLabel("label");
        AncestorEvent ancestor = new AncestorEvent(label, AncestorEvent.ANCESTOR_ADDED,label,null);
        System.out.println(ancestor.getID() + " " + (ancestor.getComponent()==label) + " " +
            (ancestor.getAncestor()==label) + " " + ancestor.getAncestorParent());
        System.out.println(new MenuEvent(label).getSource()==label);
        System.out.println(new PopupMenuEvent(label).getSource()==label);
        HyperlinkEvent link = new HyperlinkEvent(label,HyperlinkEvent.EventType.ACTIVATED,null,"link");
        System.out.println(link.getEventType() + " " + link.getDescription() + " " + link.getURL() +
            " " + link.getInputEvent() + " " + link.getSourceElement());
        TreePath a = new TreePath("a"), b = a.pathByAddingChild("b");
        System.out.println(new TreeExpansionEvent(label,b).getPath()==b);
        TreeSelectionEvent e = new TreeSelectionEvent(label,new TreePath[]{a,b},new boolean[]{false,true},a,b);
        e.getPaths()[0]=b;
        System.out.println((e.getPath()==a) + " " + e.isAddedPath() + " " + e.isAddedPath(1) +
            " " + e.isAddedPath(new TreePath("a")));
        TreeSelectionEvent copy=(TreeSelectionEvent)e.cloneWithSource(a);
        System.out.println((copy.getSource()==a) + " " + (copy.getOldLeadSelectionPath()==a) +
            " " + (copy.getNewLeadSelectionPath()==b));
        try {e.isAddedPath(2);}catch(IllegalArgumentException ex){System.out.println("bad index");}
        try {e.isAddedPath(new TreePath("x"));}catch(IllegalArgumentException ex){System.out.println("bad path");}
        e=new TreeSelectionEvent(label,b,true,a,b);
        System.out.println(e.getPaths().length + " " + e.isAddedPath());
    }
}
