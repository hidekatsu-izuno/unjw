import javax.accessibility.*;
import javax.swing.*;
import javax.swing.border.*;

public class SwingAccessible {
    static void check(Accessible a, AccessibleRole role) {
        AccessibleContext c = a.getAccessibleContext();
        System.out.println((c == a.getAccessibleContext()) + "/" + (c.getAccessibleRole() == role));
    }
    public static void main(String[] args) {
        JPanel panel = new JPanel();
        JSeparator separator = new JSeparator();
        JToolTip tip = new JToolTip();
        check(panel, AccessibleRole.PANEL);
        check(separator, AccessibleRole.SEPARATOR);
        check(tip, AccessibleRole.TOOL_TIP);
        check(new JPopupMenu(), AccessibleRole.POPUP_MENU);
        check(new CellRendererPane(), AccessibleRole.PANEL);
        tip.setTipText("help");
        System.out.println(tip.getAccessibleContext().getAccessibleDescription());
        AccessibleContext c = panel.getAccessibleContext();
        panel.add(separator);
        System.out.println(c.getAccessibleChildrenCount() + "/" + (c.getAccessibleChild(0) == separator));
        System.out.println(separator.getAccessibleContext().getAccessibleParent() == panel);
        System.out.println(SwingUtilities.getAccessibleChildrenCount(panel));
        System.out.println(SwingUtilities.getAccessibleChild(panel,0) == separator);
        System.out.println(SwingUtilities.getAccessibleIndexInParent(separator));
        panel.setOpaque(true);
        System.out.println(c.getAccessibleStateSet().contains(AccessibleState.OPAQUE));
        panel.setToolTipText("tool");
        System.out.println(c.getAccessibleDescription());
        AccessibleExtendedComponent e = (AccessibleExtendedComponent)c.getAccessibleComponent();
        System.out.println(e.getToolTipText() + "/" + (e.getAccessibleKeyBinding() == null));
        panel.setBorder(new TitledBorder("title"));
        System.out.println(c.getAccessibleName() + "/" + e.getTitledBorderText());
        panel.setBorder(new CompoundBorder(new TitledBorder("outside"), new TitledBorder("inside")));
        System.out.println(c.getAccessibleName() + "/" + e.getTitledBorderText());
        panel.putClientProperty(AccessibleContext.ACCESSIBLE_NAME_PROPERTY, "client");
        panel.putClientProperty(AccessibleContext.ACCESSIBLE_DESCRIPTION_PROPERTY, "description");
        System.out.println(c.getAccessibleName() + "/" + c.getAccessibleDescription());
        c.setAccessibleName("explicit");
        c.setAccessibleDescription("explicit desc");
        System.out.println(c.getAccessibleName() + "/" + c.getAccessibleDescription());
    }
}
