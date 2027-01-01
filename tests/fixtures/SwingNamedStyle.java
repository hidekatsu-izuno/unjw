import java.awt.event.ActionListener;
import javax.swing.event.*;
import javax.swing.text.*;

public class SwingNamedStyle extends StyleContext.NamedStyle {
    SwingNamedStyle(StyleContext context) { context.super(); }

    void test() {
        ChangeListener a = event -> System.out.println("a:" + (event.getSource() == this));
        ChangeListener b = event -> System.out.println("b:" + (event == changeEvent));
        System.out.println(listenerList.getListenerCount() + "/" + (changeEvent == null));
        addChangeListener(a);
        listenerList.add(ChangeListener.class, b);
        System.out.println(getListeners(ChangeListener.class).length + "/" + getListeners(ActionListener.class).length);
        System.out.println(getChangeListeners()[0] == b);
        addAttribute("value", "one");
        ChangeEvent previous = changeEvent;
        removeChangeListener(a);
        fireStateChanged();
        System.out.println(previous == changeEvent);
        listenerList = new EventListenerList();
        System.out.println(getChangeListeners().length);
        addAttribute("value", "two");
    }

    public static void main(String[] args) { new SwingNamedStyle(new StyleContext()).test(); }
}
