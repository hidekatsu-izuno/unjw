import java.util.Vector;
import javax.swing.*;
import javax.swing.event.*;

public class SwingLists {
    static class Log implements ListDataListener {
        final String name;
        Log(String name) { this.name = name; }
        public void contentsChanged(ListDataEvent e) { log(e); }
        public void intervalAdded(ListDataEvent e) { log(e); }
        public void intervalRemoved(ListDataEvent e) { log(e); }
        void log(ListDataEvent e) {
            ListModel<?> model = (ListModel<?>)e.getSource();
            Object selection = model instanceof ComboBoxModel ?
                    ((ComboBoxModel<?>)model).getSelectedItem() : "-";
            System.out.println(name + " " + e.getType() + " " + e.getIndex0() + "/" +
                    e.getIndex1() + " " + model.getSize() + " " + selection);
        }
    }
    static class Custom extends AbstractListModel<String> {
        public int getSize() { return 3; }
        public String getElementAt(int i) { return "item" + i; }
        void reverse() { fireContentsChanged(this, 2, 0); }
    }
    public static void main(String[] args) {
        Custom custom = new Custom();
        custom.addListDataListener(new Log("custom"));
        custom.reverse();
        DefaultListModel<String> items = new DefaultListModel<>();
        ListModel<String> model = items;
        Log a = new Log("a"), b = new Log("b");
        model.addListDataListener(a);
        items.addListDataListener(b);
        if (items.getListDataListeners()[0] != b) throw new AssertionError();
        items.addElement("two");
        items.insertElementAt("one", 0);
        model.removeListDataListener(b);
        System.out.println(items.getListeners(ListDataListener.class).length);
        System.out.println(items.set(1, "second"));
        items.add(1, "middle");
        System.out.println(items.remove(1) + "/" + model.getElementAt(1));
        items.setSize(5);
        items.setElementAt("end", 4);
        items.removeRange(1, 3);
        System.out.println(items.firstElement() + "/" + items.lastElement());
        System.out.println(items.removeElement("absent"));
        System.out.println(items.removeElement("one"));
        items.clear();
        items.clear();
        try { items.removeRange(1,0); throw new AssertionError(); }
        catch (IllegalArgumentException expected) { System.out.println("range"); }
        DefaultComboBoxModel<String> combo = new DefaultComboBoxModel<>();
        MutableComboBoxModel<String> box = combo;
        box.addListDataListener(new Log("combo"));
        box.addElement("first");
        box.addElement("third");
        box.insertElementAt("second",1);
        box.setSelectedItem("second");
        box.setSelectedItem(new String("second"));
        box.removeElementAt(1);
        box.removeElement("first");
        System.out.println(combo.getIndexOf("third") + "/" + combo.getElementAt(-1));
        combo.removeAllElements();
        box.addElement(null);
        box.addElement("after");
        box.removeElementAt(0);
        combo.removeAllElements();
        String[] array = {"A", "B"};
        combo = new DefaultComboBoxModel<>(array);
        array[0] = "changed";
        System.out.println(combo.getSelectedItem() + "/" + combo.getElementAt(0));
        Vector<String> v = new Vector<>();
        v.addElement("shared");
        combo = new DefaultComboBoxModel<>(v);
        v.addElement("new");
        System.out.println(combo.getSelectedItem() + "/" + combo.getElementAt(1));
    }
}
