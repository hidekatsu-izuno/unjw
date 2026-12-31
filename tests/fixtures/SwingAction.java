import java.awt.event.ActionEvent;
import java.beans.PropertyChangeListener;
import javax.swing.AbstractAction;
import javax.swing.Action;

public class SwingAction {
    static class Demo extends AbstractAction {
        int count;
        Demo() {}
        Demo(String name) { super(name); }
        public void actionPerformed(ActionEvent e) { count++; }
        Demo copy() throws CloneNotSupportedException { return (Demo) super.clone(); }
    }
    public static void main(String[] args) throws Exception {
        Demo blank = new Demo();
        System.out.println(blank.getKeys() == null);
        System.out.println(blank.getPropertyChangeListeners().length);
        Demo a = new Demo("run");
        System.out.println(a.getValue(Action.NAME));
        PropertyChangeListener listener = e -> System.out.println(e.getPropertyName()
                + "/" + e.getOldValue() + "/" + e.getNewValue());
        a.addPropertyChangeListener(listener);
        a.setEnabled(false);
        a.putValue("enabled", "wrong type");
        a.putValue("enabled", Boolean.TRUE);
        System.out.println(a.isEnabled() + "/" + a.getValue("enabled"));
        a.putValue(new String("enabled"), "ordinary");
        System.out.println(a.getValue(new String("enabled")));
        a.putValue(Action.NAME, "start");
        a.putValue(Action.NAME, new String("start"));
        a.putValue(Action.SHORT_DESCRIPTION, "hello");
        a.putValue(Action.SHORT_DESCRIPTION, null);
        a.actionPerformed(null);
        Demo cloned = a.copy();
        cloned.putValue(Action.NAME, "other");
        System.out.println(cloned.count + "/" + cloned.getValue(Action.NAME) + "/" + a.getValue(Action.NAME));
        a.removePropertyChangeListener(listener);
        System.out.println(cloned.getPropertyChangeListeners().length);
        Object[] keys = a.getKeys();
        keys[0] = null;
        System.out.println(a.getKeys()[0] + "/" + keys.length);
        a.putValue(Action.NAME, null);
        a.putValue(new String("enabled"), null);
        System.out.println(a.getKeys().length);
    }
}
