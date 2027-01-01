import java.awt.event.*;
import java.text.AttributedString;
import javax.swing.*;
import javax.swing.text.*;

public class SwingImeDispatch {
    static class Passive extends JTextArea {
        protected void processKeyEvent(KeyEvent e) {
            System.out.println("key/" + e.getID() + "/" + e.getKeyChar());
            e.consume();
        }

        void commit(String value) {
            processInputMethodEvent(new InputMethodEvent(this, InputMethodEvent.INPUT_METHOD_TEXT_CHANGED,
                    new AttributedString(value).getIterator(), value.length(), null, null));
            System.out.println("text/" + getText());
        }
    }

    static class Active extends Passive {
        protected void processInputMethodEvent(InputMethodEvent event) {
            super.processInputMethodEvent(event);
        }
    }

    static class Binding extends AbstractAction {
        Binding(String name) { super(name); }
        public void actionPerformed(ActionEvent e) {
            System.out.println(getValue(NAME) + "/" + e.getActionCommand() + "/"
                    + (e.getSource() instanceof Active) + "/" + (e.getWhen() > 0));
        }
    }

    public static void main(String[] args) throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            new Passive().commit("xy");
            Active editor = new Active();
            Keymap map = JTextComponent.addKeymap(null, null);
            map.setDefaultAction(new Binding("default"));
            map.addActionForKeyStroke(KeyStroke.getKeyStroke('x'), new Binding("x"));
            editor.setKeymap(map);
            editor.commit("x");
            editor.commit("xy");
            editor.commit("y");
            editor.setKeymap(null);
            editor.commit("z");
        });
    }
}
