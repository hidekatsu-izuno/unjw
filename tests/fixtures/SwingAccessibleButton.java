import javax.swing.*;
import javax.accessibility.*;

public class SwingAccessibleButton {
    static void role(AbstractButton button, AccessibleRole role) {
        AccessibleContext c = button.getAccessibleContext();
        System.out.println((c == button.getAccessibleContext()) + "/" + (c.getAccessibleRole() == role) + "/" + c.getAccessibleName());
    }
    public static void main(String[] args) {
        role(new JButton("Go"), AccessibleRole.PUSH_BUTTON);
        role(new JRadioButton("A"), AccessibleRole.RADIO_BUTTON);
        role(new JCheckBox("B"), AccessibleRole.CHECK_BOX);
        JToggleButton b = new JToggleButton("C");
        role(b, AccessibleRole.TOGGLE_BUTTON);
        AccessibleContext c = b.getAccessibleContext();
        c.addPropertyChangeListener(e -> {
            if (e.getNewValue() == AccessibleState.CHECKED) System.out.println("checked");
            if (e.getOldValue() == AccessibleState.CHECKED) System.out.println("unchecked");
        });
        AccessibleValue v = c.getAccessibleValue();
        System.out.println(v.getMinimumAccessibleValue() + "/" + v.getCurrentAccessibleValue() + "/" + v.getMaximumAccessibleValue());
        System.out.println(v.setCurrentAccessibleValue(null));
        System.out.println(v.setCurrentAccessibleValue(Integer.valueOf(-3)));
        System.out.println(c.getAccessibleStateSet().contains(AccessibleState.CHECKED));
        AccessibleAction a = c.getAccessibleAction();
        System.out.println(a.getAccessibleActionCount() + "/" + a.getAccessibleActionDescription(0));
        System.out.println(a.doAccessibleAction(1) + "/" + a.doAccessibleAction(0));
        System.out.println(v.getCurrentAccessibleValue());
    }
}
