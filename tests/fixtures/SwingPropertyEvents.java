import java.beans.*;
import javax.swing.*;
import javax.swing.event.*;

public class SwingPropertyEvents {
    public static void main(String[] args) {
        SwingPropertyChangeSupport support = new SwingPropertyChangeSupport("source");
        System.out.println(support.isNotifyOnEDT() + " " + SwingUtilities.isEventDispatchThread());
        support.addPropertyChangeListener(e -> System.out.println(e.getPropertyName() + " " +
            e.getOldValue() + " " + e.getNewValue() + " " + e.getSource()));
        support.firePropertyChange("width",1,2);
        support.firePropertyChange("width",2,2);
        try {support.firePropertyChange((PropertyChangeEvent)null);}
        catch(NullPointerException e){System.out.println("no event");}
        SwingPropertyChangeSupport queued = new SwingPropertyChangeSupport("source", true);
        System.out.println(queued.isNotifyOnEDT());
        queued.addPropertyChangeListener(e -> System.out.println(e.getPropertyName() + " " + SwingUtilities.isEventDispatchThread()));
        queued.firePropertyChange("queued",1,2);
        SwingUtilities.invokeLater(() -> {
            queued.firePropertyChange("nested", 2, 3);
            SwingUtilities.invokeLater(() -> System.out.println("tail " + SwingUtilities.isEventDispatchThread()));
            System.out.println("dispatched " + SwingUtilities.isEventDispatchThread());
        });
    }
}
