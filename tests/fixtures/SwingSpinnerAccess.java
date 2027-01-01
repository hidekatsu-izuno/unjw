import javax.accessibility.*;
import javax.swing.*;

public class SwingSpinnerAccess {
    public static void main(String[] args) {
        JSpinner spinner = new JSpinner(new SpinnerNumberModel(1, 0, 2, 1));
        AccessibleContext c = spinner.getAccessibleContext();
        System.out.println((c.getAccessibleRole() == AccessibleRole.SPIN_BOX) + "/" + (c == spinner.getAccessibleContext()));
        System.out.println(c.getAccessibleChildrenCount() + "/" + (c.getAccessibleChild(0) == spinner.getEditor()) +
                "/" + (c.getAccessibleChild(-1) == null));
        AccessibleValue v = c.getAccessibleValue();
        AccessibleAction a = c.getAccessibleAction();
        System.out.println(v.getMinimumAccessibleValue() + "/" + v.getCurrentAccessibleValue() + "/" + v.getMaximumAccessibleValue());
        System.out.println(a.getAccessibleActionCount() + "/" + a.getAccessibleActionDescription(0) + "/" +
                a.getAccessibleActionDescription(1) + "/" + a.getAccessibleActionDescription(2));
        c.addPropertyChangeListener(e -> {
            if ("AccessibleValue".equals(e.getPropertyName()) || "AccessibleText".equals(e.getPropertyName()))
                System.out.println(e.getPropertyName() + "/" + e.getOldValue() + "/" + e.getNewValue());
        });
        System.out.println(a.doAccessibleAction(0) + "/" + a.doAccessibleAction(0) + "/" + a.doAccessibleAction(1));
        System.out.println(a.doAccessibleAction(-1) + "/" + v.setCurrentAccessibleValue(0) + "/" + spinner.getValue());
        AccessibleText text = c.getAccessibleText();
        System.out.println(text.getCharCount() + "/" + text.getAtIndex(AccessibleText.CHARACTER, 0));
        JSpinner list = new JSpinner(new SpinnerListModel(new String[]{"A", "B"}));
        AccessibleValue listValue = list.getAccessibleContext().getAccessibleValue();
        System.out.println(listValue.getCurrentAccessibleValue() + "/" + listValue.getMaximumAccessibleValue() +
                "/" + listValue.setCurrentAccessibleValue(1));
    }
}
