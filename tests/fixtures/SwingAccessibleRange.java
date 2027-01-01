import javax.accessibility.*;
import javax.swing.*;

public class SwingAccessibleRange {
    static void inspect(AccessibleContext c) {
        AccessibleStateSet states = c.getAccessibleStateSet();
        System.out.println(c.getAccessibleRole() + " " + states.contains(AccessibleState.BUSY)
            + " " + states.contains(AccessibleState.VERTICAL) + " " + states.contains(AccessibleState.HORIZONTAL));
        AccessibleValue v = c.getAccessibleValue();
        System.out.println(v.getMinimumAccessibleValue() + " " + v.getCurrentAccessibleValue() + " " + v.getMaximumAccessibleValue());
        System.out.println(v.setCurrentAccessibleValue(null) + " " + v.setCurrentAccessibleValue(6));
    }
    public static void main(String[] args) {
        DefaultBoundedRangeModel m = new DefaultBoundedRangeModel(5, 2, 1, 12);
        JProgressBar b = new JProgressBar(m);
        JSlider s = new JSlider(m);
        s.setOrientation(JSlider.VERTICAL);
        inspect(b.getAccessibleContext());
        m.setValueIsAdjusting(true);
        AccessibleContext c = s.getAccessibleContext();
        inspect(c);
        c.addPropertyChangeListener(e -> {
            if (AccessibleContext.ACCESSIBLE_VALUE_PROPERTY.equals(e.getPropertyName()))
                System.out.println(e.getOldValue() + "->" + e.getNewValue());
        });
        AccessibleAction a = c.getAccessibleAction();
        System.out.println(a.getAccessibleActionCount());
        for (int i = -1; i <= 2; i++) {
            System.out.println(a.getAccessibleActionDescription(i) + " " + a.doAccessibleAction(i) + " " + m.getValue());
        }
    }
}
