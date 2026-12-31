import java.awt.event.*;
import javax.accessibility.*;
import javax.swing.*;

public class SwingAccessibleEvents extends JComponent implements Accessible {
    class Info extends AccessibleJComponent {
        void emit() {
            FocusListener focus = new AccessibleFocusHandler() {};
            focus.focusGained(new FocusEvent(SwingAccessibleEvents.this,FocusEvent.FOCUS_GAINED));
            focus.focusLost(new FocusEvent(SwingAccessibleEvents.this,FocusEvent.FOCUS_LOST));
            ContainerListener children = new AccessibleContainerHandler() {};
            JPanel child = new JPanel();
            children.componentAdded(new ContainerEvent(SwingAccessibleEvents.this, ContainerEvent.COMPONENT_ADDED,child));
            children.componentRemoved(new ContainerEvent(SwingAccessibleEvents.this, ContainerEvent.COMPONENT_REMOVED,child));
        }
    }
    public AccessibleContext getAccessibleContext() {
        if (accessibleContext == null) accessibleContext = new Info();
        return accessibleContext;
    }
    public static void main(String[] args) {
        SwingAccessibleEvents source = new SwingAccessibleEvents();
        Info info = (Info)source.getAccessibleContext();
        info.addPropertyChangeListener(event -> System.out.println(event.getPropertyName()+"/"+
            (event.getOldValue() == null)+"/"+(event.getNewValue() == null)));
        info.emit();
    }
}
