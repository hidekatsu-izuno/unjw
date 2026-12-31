import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.event.*;

public class SwingAncestor {
    static class View extends JComponent {}
    static class Observer implements AncestorListener {
        final int n;
        Observer(int id) { n = id; }
        public void ancestorAdded(AncestorEvent e){System.out.println("added");}
        public void ancestorRemoved(AncestorEvent e){System.out.println("removed");}
        public void ancestorMoved(AncestorEvent e){
            System.out.println(n + "/" + e.getID() + "/" + (e.getComponent() == child) + "/" +
                (e.getAncestor() == middle) + "/" + (e.getAncestorParent() == root));
        }
    }
    static View root = new View(), child = new View();
    static Container middle = new Container();
    static void counts() {
        System.out.println(child.getComponentListeners().length + "/" +
            middle.getComponentListeners().length + "/" + root.getComponentListeners().length);
    }
    public static void main(String[] args) {
        root.add(middle);
        middle.add(child);
        Observer a = new Observer(1), b = new Observer(2);
        counts();
        child.addAncestorListener(a);
        child.addAncestorListener(b);
        counts();
        for (ComponentListener l : middle.getComponentListeners()) {
            l.componentMoved(new ComponentEvent(middle, ComponentEvent.COMPONENT_MOVED));
            l.componentHidden(new ComponentEvent(middle, ComponentEvent.COMPONENT_HIDDEN));
            counts();
            l.componentShown(new ComponentEvent(middle, ComponentEvent.COMPONENT_SHOWN));
            counts();
        }
        child.removeAncestorListener(a);
        counts();
        child.removeAncestorListener(b);
        counts();
    }
}
