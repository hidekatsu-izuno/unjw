import javax.accessibility.*;
import javax.swing.*;
import javax.swing.plaf.basic.ComboPopup;

public class SwingComboAccess {
    static void selection(AccessibleSelection s) {
        System.out.println(s.getAccessibleSelectionCount() + "/" +
            s.isAccessibleChildSelected(0) + "/" + s.isAccessibleChildSelected(1));
    }

    public static void main(String[] args) {
        JComboBox<String> box = new JComboBox<>(new String[]{"zero", "one"});
        AccessibleContext c = box.getAccessibleContext();
        System.out.println((box.getAccessibleContext() == c) + "/" +
            (c.getAccessibleRole() == AccessibleRole.COMBO_BOX) + "/" +
            c.getAccessibleStateSet().contains(AccessibleState.COLLAPSED));
        AccessibleAction action = c.getAccessibleAction();
        System.out.println(action.getAccessibleActionCount() + "/" +
            action.getAccessibleActionDescription(0) + "/" +
            action.getAccessibleActionDescription(1) + "/" + action.doAccessibleAction(-1));
        AccessibleSelection s = c.getAccessibleSelection();
        selection(s);
        s.addAccessibleSelection(1);
        selection(s);
        s.removeAccessibleSelection(0);
        selection(s);
        s.removeAccessibleSelection(1);
        s.selectAllAccessibleSelection();
        selection(s);
        s.addAccessibleSelection(0);
        System.out.println(c.getAccessibleChildrenCount() + "/" + (c.getAccessibleChild(1) == null));
        ComboPopup popup = (ComboPopup)c.getAccessibleChild(0);
        System.out.println((popup.getList().getModel() == box.getModel()) + "/" +
            popup.getList().getSelectionMode() + "/" + popup.getList().getSelectedIndex());
        box.setEditable(true);
        System.out.println(c.getAccessibleChildrenCount() + "/" +
            (c.getAccessibleChild(1) == box.getEditor().getEditorComponent()));
    }
}
