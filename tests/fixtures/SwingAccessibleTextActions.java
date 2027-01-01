import java.awt.event.ActionEvent;
import javax.accessibility.*;
import javax.swing.*;
import javax.swing.text.*;

public class SwingAccessibleTextActions {
    static class Editor extends JTextArea {
        private final Action action = new AbstractAction("append") {
            public void actionPerformed(ActionEvent e) {
                System.out.println((e.getSource() == Editor.this) + "/" + e.getID() + "/" + e.getActionCommand());
                append("!");
            }
        };
        public Action[] getActions() {
            // JTextArea installs its keyboard bindings before this subclass initializes its action.
            return action == null ? super.getActions() : new Action[] {action};
        }
    }
    public static void main(String[] args) {
        Editor area = new Editor();
        area.setText("ok");
        AccessibleContext context = area.getAccessibleContext();
        AccessibleAction action = context.getAccessibleAction();
        System.out.println(action.getAccessibleActionCount() + "/" + action.getAccessibleActionDescription(0)
                + "/" + action.getAccessibleActionDescription(1));
        System.out.println(action.doAccessibleAction(-1) + "/" + action.doAccessibleAction(0) + "/" + area.getText());
        AccessibleText text = context.getAccessibleText();
        System.out.println(text.getIndexAtPoint(null) + "/" + text.getCharacterBounds(-1) + "/" + text.getCharacterBounds(0));
        AccessibleExtendedText extended = (AccessibleExtendedText) text;
        System.out.println(extended.getTextBounds(2, 1) + "/" + extended.getTextBounds(0, 3));
        JTextPane pane = new JTextPane();
        pane.setText("xyz");
        AccessibleEditableText editable = pane.getAccessibleContext().getAccessibleEditableText();
        SimpleAttributeSet attrs = new SimpleAttributeSet();
        StyleConstants.setBold(attrs, true);
        editable.setAttributes(0, 2, attrs);
        System.out.println(StyleConstants.isBold(editable.getCharacterAttribute(0)) + "/" +
                StyleConstants.isBold(editable.getCharacterAttribute(2)));
    }
}
