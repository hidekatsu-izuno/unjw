import java.awt.*;
import javax.accessibility.*;
import javax.swing.*;
import javax.swing.text.html.*;

public class SwingHtmlComponent {
    static void state(AccessibleContext context) {
        AccessibleComponent c = context.getAccessibleComponent();
        AccessibleStateSet states = context.getAccessibleStateSet();
        System.out.println((context == c) + "/" + c.isEnabled() + "/" + c.isFocusTraversable()
            + "/" + states.contains(AccessibleState.ENABLED)
            + "/" + states.contains(AccessibleState.EDITABLE)
            + "/" + states.contains(AccessibleState.FOCUSABLE)
            + "/" + states.contains(AccessibleState.VISIBLE));
    }
    public static void main(String[] args) {
        JEditorPane pane = new JEditorPane();
        HTMLEditorKit kit = new HTMLEditorKit();
        pane.setEditorKit(kit);
        pane.setText("<html><body>value</body></html>");
        AccessibleContext root = kit.getAccessibleContext();
        AccessibleComponent component = root.getAccessibleComponent();
        state(root);
        component.setForeground(Color.RED);
        component.setBackground(Color.YELLOW);
        System.out.println(pane.getForeground().equals(Color.RED) + "/"
            + pane.getBackground().equals(Color.YELLOW));
        pane.setEditable(false);
        component.setEnabled(false);
        state(root);
        state(root.getAccessibleChild(0).getAccessibleContext());
        component.setSize(new Dimension(101, 43));
        component.setLocation(new Point(8, 11));
        component.setBounds(new Rectangle(1, 2, 3, 4));
        System.out.println(pane.getX() + "/" + pane.getY() + "/" + pane.getWidth() + "/" + pane.getHeight());
    }
}
