import java.beans.*;
import javax.swing.*;
import javax.swing.event.*;
public class SwingComponentEvents {
    static class View extends JComponent {
        void change(String target) throws PropertyVetoException {
            fireVetoableChange("key","old",target);
        }
        void register(ChangeListener listener) { listenerList.add(ChangeListener.class,listener); }
    }
    static class Observer implements AncestorListener {
        public void ancestorAdded(AncestorEvent event) {}
        public void ancestorRemoved(AncestorEvent event) {}
        public void ancestorMoved(AncestorEvent event) {}
    }
    public static void main(String[] args) throws Exception {
        View v=new View();
        ChangeListener listener=e->{};
        v.register(listener);
        System.out.println(v.getListeners(ChangeListener.class)[0]==listener);
        Observer a=new Observer(), b=new Observer();
        v.addAncestorListener(a);
        v.addAncestorListener(b);
        System.out.println(v.getAncestorListeners()[0]==b);
        v.removeAncestorListener(a);
        System.out.println(v.getListeners(AncestorListener.class).length);
        v.removeAncestorListener(b);
        System.out.println(v.getAncestorListeners().length);
        VetoableChangeListener veto=e->{
            System.out.println(e.getPropertyName()+"/"+e.getOldValue()+"/"+e.getNewValue());
            if ("blocked".equals(e.getNewValue())) throw new PropertyVetoException("no",e);
        };
        System.out.println(v.getVetoableChangeListeners().length);
        v.addVetoableChangeListener(veto);
        System.out.println(v.getListeners(VetoableChangeListener.class)[0]==veto);
        v.change("ok");
        try{v.change("blocked");}catch(PropertyVetoException expected){System.out.println("veto");}
        v.removeVetoableChangeListener(veto);
        v.change("ignored");
        System.out.println(v.getVetoableChangeListeners().length);
        JButton button=new JButton();
        button.addAncestorListener(a);
        System.out.println(button.getListeners(AncestorListener.class)[0]==a);
    }
}
