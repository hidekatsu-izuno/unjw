import javax.accessibility.*;
import javax.swing.*;

public class SwingFrameValue {
    public static void main(String[] args) {
        JInternalFrame f = new JInternalFrame("title");
        AccessibleContext a = f.getAccessibleContext();
        System.out.println(a.getAccessibleName());
        f.putClientProperty(AccessibleContext.ACCESSIBLE_NAME_PROPERTY, "property");
        System.out.println(a.getAccessibleName());
        a.setAccessibleName("named");
        System.out.println(a.getAccessibleName());
        AccessibleValue frame = a.getAccessibleValue();
        AccessibleValue icon = f.getDesktopIcon().getAccessibleContext().getAccessibleValue();
        System.out.println(frame.setCurrentAccessibleValue(42));
        System.out.println(icon.getCurrentAccessibleValue());
        System.out.println(icon.setCurrentAccessibleValue(-17));
        System.out.println(frame.getCurrentAccessibleValue());
        System.out.println(icon.setCurrentAccessibleValue(null));
        System.out.println(icon.getMinimumAccessibleValue());
        System.out.println(frame.getMaximumAccessibleValue());
    }
}
