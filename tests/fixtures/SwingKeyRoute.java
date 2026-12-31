import java.awt.event.*;
import javax.swing.*;
public class SwingKeyRoute {
    static class View extends JComponent {}
    public static void main(String[] args) {
        View root = new View(), child = new View();
        root.add(child);
        KeyStroke key = KeyStroke.getKeyStroke("A");
        KeyEvent event = new KeyEvent(child, KeyEvent.KEY_PRESSED, 7, 0, KeyEvent.VK_A, 'a');
        ActionListener log = e -> System.out.println(e.getActionCommand());
        root.registerKeyboardAction(log, "root", key, 1);
        child.registerKeyboardAction(log, "child", key, 1);
        child.registerKeyboardAction(log, "focused", key, 0);
        System.out.println(SwingUtilities.processKeyBindings(event));
        child.setInputMap(0, null);
        System.out.println(SwingUtilities.processKeyBindings(event));
        child.setEnabled(false);
        System.out.println(SwingUtilities.processKeyBindings(event));
        event.consume();
        System.out.println(SwingUtilities.processKeyBindings(event));
        System.out.println(SwingUtilities.processKeyBindings(null));
        root.registerKeyboardAction(log,"typed",KeyStroke.getKeyStroke('a'),1);
        event = new KeyEvent(child, KeyEvent.KEY_TYPED, 8, InputEvent.SHIFT_DOWN_MASK, KeyEvent.VK_UNDEFINED, 'a');
        System.out.println(SwingUtilities.processKeyBindings(event));
    }
}
