import java.awt.event.*;
import javax.swing.*;

public class SwingKeyboard {
    static class View extends JComponent {
        boolean fire(KeyStroke key, KeyEvent event) {
            return processKeyBinding(key, event, WHEN_FOCUSED, true);
        }
    }
    static class Command extends AbstractAction {
        Command() { super("command"); }
        public void actionPerformed(ActionEvent e) {
            System.out.println("command/" + e.getActionCommand() + "/" + e.getWhen() + "/" + e.getModifiers());
        }
    }
    public static void main(String[] args) {
        View view = new View();
        KeyStroke key = KeyStroke.getKeyStroke("A");
        KeyEvent event = new KeyEvent(view, KeyEvent.KEY_PRESSED, 123L, 0, KeyEvent.VK_A, 'a');
        ActionListener log = e -> System.out.println("listener/" + (e.getSource() == view) + "/" + e.getActionCommand());
        view.registerKeyboardAction(log, key, 0);
        System.out.println(view.getActionForKeyStroke(key) == log);
        System.out.println(view.fire(key,event));
        view.registerKeyboardAction(log, "explicit", key, 0);
        System.out.println(view.fire(key,event));
        view.registerKeyboardAction(null, key, 0);
        System.out.println(view.fire(key,event));
        Command action = new Command();
        view.registerKeyboardAction(action,"wrapped",key,0);
        Action adapter = view.getActionMap().get(view.getInputMap().get(key));
        System.out.println(adapter.getValue(Action.NAME));
        System.out.println(view.fire(key,event));
        action.setEnabled(false);
        System.out.println(view.fire(key,event));
        action.setEnabled(true);
        view.unregisterKeyboardAction(key);
        System.out.println(view.fire(key,event));
        System.out.println(SwingUtilities.notifyAction(action,key,event,view,7));
        action.putValue(Action.ACTION_COMMAND_KEY, Integer.valueOf(42));
        System.out.println(SwingUtilities.notifyAction(action,key,event,view,8));
        System.out.println(SwingUtilities.notifyAction(null,key,event,view,0));
        JToggleButton toggle = new JToggleButton();
        action.putValue(Action.SELECTED_KEY, Boolean.FALSE);
        event = new KeyEvent(toggle, KeyEvent.KEY_PRESSED, 111L, 0, KeyEvent.VK_A, 'a');
        SwingUtilities.notifyAction(action,key,event,view,9);
        System.out.println(toggle.isSelected());
    }
}
