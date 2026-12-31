import javax.swing.*;
import javax.accessibility.*;
public class SwingAccessibleScroll {
    public static void main(String[] args) {
        JScrollPane pane = new JScrollPane();
        AccessibleContext context = pane.getAccessibleContext();
        System.out.println(context.getAccessibleRole() == AccessibleRole.SCROLL_PANE);
        System.out.println(context.getAccessibleRelationSet().get(AccessibleRelation.CONTROLLED_BY).getTarget().length);
        JScrollBar bar = pane.getVerticalScrollBar();
        AccessibleContext ac = bar.getAccessibleContext();
        System.out.println(ac.getAccessibleRole() == AccessibleRole.SCROLL_BAR);
        System.out.println(ac.getAccessibleRelationSet().get(AccessibleRelation.CONTROLLER_FOR).getTarget()[0] == pane);
        JScrollBar separate = new JScrollBar(JScrollBar.HORIZONTAL, 3, 6, 1, 40);
        separate.setValueIsAdjusting(true);
        ac = separate.getAccessibleContext();
        AccessibleValue value = ac.getAccessibleValue();
        System.out.println(ac.getAccessibleStateSet().contains(AccessibleState.BUSY));
        System.out.println(ac.getAccessibleStateSet().contains(AccessibleState.HORIZONTAL));
        System.out.println(value.getMinimumAccessibleValue() + "/" + value.getCurrentAccessibleValue() + "/" + value.getMaximumAccessibleValue());
        System.out.println(value.setCurrentAccessibleValue(null) + "/" + value.setCurrentAccessibleValue(50) + "/" + separate.getValue());
    }
}
