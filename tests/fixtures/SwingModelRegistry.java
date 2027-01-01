import javax.swing.*;
import javax.swing.event.*;

public class SwingModelRegistry {
    static final ChangeListener first = e -> System.out.println("first");
    static final ChangeListener second = e -> System.out.println("second");
    static final class Range extends DefaultBoundedRangeModel {
        void test() {
            listenerList.add(ChangeListener.class, first);
            addChangeListener(second);
            System.out.println(listenerList.getListenerCount());
            setValue(23);
            listenerList = new EventListenerList();
            System.out.println(getChangeListeners().length);
            System.out.println(toString());
        }
    }
    static final class Single extends DefaultSingleSelectionModel {
        void test() {
            listenerList.add(ChangeListener.class, first);
            setSelectedIndex(2);
            removeChangeListener(first);
            System.out.println(listenerList.getListenerCount());
        }
    }
    static final class Button extends DefaultButtonModel {
        void test() {
            listenerList.add(ChangeListener.class, first);
            addActionListener(e -> System.out.println("press"));
            setArmed(true);
            setPressed(true);
            setPressed(false);
            System.out.println(listenerList.getListenerCount());
        }
    }
    static final class List extends DefaultListModel<String> {
        void test() {
            listenerList.add(ListDataListener.class, new ListDataListener() {
                public void contentsChanged(ListDataEvent e) {}
                public void intervalAdded(ListDataEvent e) { System.out.println("add " + e.getIndex0()); }
                public void intervalRemoved(ListDataEvent e) {}
            });
            addElement("a");
            System.out.println(getListDataListeners().length);
        }
    }
    static final class Selection extends DefaultListSelectionModel {
        public int hashCode() { return 42; }
        protected void fireValueChanged(boolean b) {
            System.out.println("adjust " + b);
            super.fireValueChanged(b);
        }
        void test() throws Exception {
            listenerList.add(ListSelectionListener.class, e -> System.out.println(e.getFirstIndex() + "-" + e.getLastIndex() + ":" + e.getValueIsAdjusting()));
            leadAnchorNotificationEnabled = false;
            System.out.println(isLeadAnchorNotificationEnabled());
            setValueIsAdjusting(true);
            addSelectionInterval(1, 2);
            addSelectionInterval(5, 5);
            System.out.println(toString());
            fireValueChanged(false);
            setValueIsAdjusting(false);
            setLeadAnchorNotificationEnabled(true);
            System.out.println(leadAnchorNotificationEnabled);
            System.out.println(((DefaultListSelectionModel)clone()).getListSelectionListeners().length);
        }
    }
    public static void main(String[] args) throws Exception {
        new Range().test();
        new Single().test();
        new Button().test();
        new List().test();
        new Selection().test();
    }
}
