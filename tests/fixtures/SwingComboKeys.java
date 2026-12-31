import java.awt.event.*;
import javax.swing.*;
import javax.swing.event.*;

public class SwingComboKeys {
    static class Box extends JComboBox<String> {
        int hides;
        public void hidePopup() { hides++; }
        boolean bind(KeyEvent e) {
            return processKeyBinding(KeyStroke.getKeyStrokeForEvent(e), e, WHEN_FOCUSED, true);
        }
    }
    public static void main(String[] args) {
        Box b = new Box();
        b.hides = 0;
        AncestorListener[] listeners = b.getAncestorListeners();
        System.out.println(listeners.length);
        for (AncestorListener l : listeners) {
            l.ancestorAdded(new AncestorEvent(b, 1, b, null));
            l.ancestorMoved(new AncestorEvent(b, 3, b, null));
            l.ancestorMoved(new AncestorEvent(new JPanel(), 3, b, null));
            l.ancestorRemoved(new AncestorEvent(b, 2, b, null));
        }
        System.out.println(b.hides);
        b.processKeyEvent(new KeyEvent(b, 401, 0, 0, KeyEvent.VK_TAB, '\t'));
        System.out.println(b.hides);
        b.setEditable(true);
        JComponent editor = (JComponent)b.getEditor().getEditorComponent();
        KeyEvent e = new KeyEvent(b, 401, 1, 0, KeyEvent.VK_F11, KeyEvent.CHAR_UNDEFINED);
        editor.registerKeyboardAction(a -> System.out.println("editor"), KeyStroke.getKeyStrokeForEvent(e), 0);
        System.out.println(b.bind(e));
        b.putClientProperty("JComboBox.isTableCellEditor", Boolean.TRUE);
        System.out.println(b.bind(e));
    }
}
