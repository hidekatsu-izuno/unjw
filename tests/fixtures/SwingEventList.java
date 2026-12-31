import javax.swing.event.*;

public class SwingEventList {
    static class Watch implements ChangeListener {
        String name;
        Watch(String n) { name=n; }
        public void stateChanged(ChangeEvent e) {}
        public String toString() { return name; }
    }
    @SuppressWarnings({"unchecked", "rawtypes"})
    public static void main(String[] args) {
        EventListenerList list = new EventListenerList();
        Watch a = new Watch("a"), b = new Watch("b");
        list.add(ChangeListener.class, a);
        list.add(ChangeListener.class, b);
        list.add(ChangeListener.class, a);
        list.add(ChangeListener.class, null);
        Object[] before = list.getListenerList();
        for (ChangeListener l : list.getListeners(ChangeListener.class)) System.out.print(l);
        System.out.println();
        list.remove(ChangeListener.class,a);
        System.out.println(list.getListenerCount() + "/" + list.getListenerCount(ChangeListener.class) +
            "/" + before.length + "/" + list.getListenerList().length);
        System.out.println(list);
        CaretListener caret = e -> System.out.println(e.getDot() + "/" + e.getMark());
        list.add(CaretListener.class,caret);
        list.getListeners(CaretListener.class)[0].caretUpdate(new CaretEvent(a) {
            public int getDot(){return 4;}
            public int getMark(){return 3;}
        });
        for (ChangeListener l : list.getListeners(ChangeListener.class)) System.out.print(l);
        System.out.println();
        list.remove(CaretListener.class,caret);
        System.out.println(list.getListeners(CaretListener.class).length);
        try { list.add((Class)CaretListener.class,a); }
        catch (IllegalArgumentException e){System.out.println("wrong type");}
    }
}
