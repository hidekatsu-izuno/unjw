import javax.swing.*;
import javax.accessibility.*;

public class SwingTabAccess {
    public static void main(String[] args) {
        JTabbedPane tabs = new JTabbedPane();
        JLabel child = new JLabel("text");
        tabs.addTab("alpha", null, child, "hint");
        tabs.addTab("beta", null);
        AccessibleContext c = tabs.getAccessibleContext();
        AccessibleSelection s = c.getAccessibleSelection();
        System.out.println((c.getAccessibleRole() == AccessibleRole.PAGE_TAB_LIST) + "/" +
                c.getAccessibleName() + "/" + c.getAccessibleChildrenCount());
        Accessible a = c.getAccessibleChild(0);
        AccessibleContext page = a.getAccessibleContext();
        System.out.println((page.getAccessibleRole() == AccessibleRole.PAGE_TAB) + "/" +
                page.getAccessibleName() + "/" + page.getAccessibleDescription());
        System.out.println(page.getAccessibleChildrenCount() + "/" + (page.getAccessibleChild(0) == child));
        System.out.println((c.getAccessibleChild(-1) == null) + "/" + (c.getAccessibleChild(2) == null));
        System.out.println(s.getAccessibleSelectionCount() + "/" + (s.getAccessibleSelection(0) == a));
        s.addAccessibleSelection(1);
        s.clearAccessibleSelection();
        System.out.println(c.getAccessibleName() + "/" + s.isAccessibleChildSelected(1));
        AccessibleValue v = page.getAccessibleValue();
        System.out.println(v.getCurrentAccessibleValue() + "/" + v.setCurrentAccessibleValue(1));
        System.out.println(v.getCurrentAccessibleValue() + "/" + v.setCurrentAccessibleValue(0));
        tabs.insertTab("new", null, null, null, 0);
        tabs.setTitleAt(1, "updated");
        System.out.println((c.getAccessibleChild(1) == a) + "/" + page.getAccessibleIndexInParent()
                + "/" + page.getAccessibleName() + "/" + c.getAccessibleName());
    }
}
